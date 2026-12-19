// Run with Playwright and Chromium available: node scripts/check-model-badges.cjs <output-dir>
const { chromium } = require("playwright");
const { mkdirSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const assert = require("node:assert/strict");

const out = process.argv[2] ?? "target/model-badges";
const results = [];

// Use the browser fixture, holding transient progress states across snapshot polls.
const fixture = {
  name: "windows-model-progress",
  enforce: "pre",
  transform(source, id) {
    if (id.endsWith("/src/lib/platform-capabilities.ts")) {
      return source.replace("capabilities: PlatformCapabilities | undefined;",
        'capabilities: PlatformCapabilities | undefined = { platform: "windows" };');
    }
    if (id.endsWith("/src/lib/tauri-client.ts")) {
      return source.replaceAll("settledBrowserModels(browserSnapshot.models ?? mockModels())",
        "(browserSnapshot.models ?? mockModels())");
    }
    if (id.endsWith("/src/main.tsx")) {
      return source.replace("seedBrowserFixtures(devFixtures());", `
        const data = devFixtures();
        const params = new URLSearchParams(location.search);
        data.settings.theme_mode = params.get("theme");
        data.models.find(m => m.id === "whisper-medium").status = params.get("status");
        seedBrowserFixtures(data);
      `);
    }
  },
};

function measure(badge) {
  const style = getComputedStyle(badge);
  const ctx = document.createElement("canvas").getContext("2d");
  function luminance(color) {
    ctx.fillStyle = color;
    ctx.fillRect(0, 0, 1, 1);
    const [r, g, b] = Array.from(ctx.getImageData(0, 0, 1, 1).data, byte => {
      const v = byte / 255;
      return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  const a = luminance(style.color);
  const b = luminance(style.backgroundColor);
  return {
    ratio: (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05),
    clipped: badge.scrollWidth > badge.clientWidth || document.documentElement.scrollWidth > innerWidth,
  };
}

async function main() {
  mkdirSync(out, { recursive: true });
  const { createServer } = await import("vite");
  const server = await createServer({ plugins: [fixture], server: { port: 0, strictPort: false } });
  let browser;
  try {
    await server.listen();
    browser = await chromium.launch();
    const page = await browser.newPage();
    for (const theme of ["dark", "light"]) {
      for (const status of ["downloading", "verifying", "extracting"]) {
        await page.goto(server.resolvedUrls.local[0] + `?theme=${theme}&status=${status}`);
        await page.getByRole("button", { name: /^Settings/ }).first().click();
        await page.getByRole("tab", { name: /^Models/ }).click();
        const card = page.locator(".model-row").filter({ hasText: "Whisper Medium" });
        const badge = card.locator('[data-slot="badge"]');
        await badge.waitFor();
        assert.equal(await page.locator("html").getAttribute("data-theme"), theme);
        assert.equal((await badge.innerText()).toLowerCase(), status);
        for (const width of [1040, 760]) {
          await page.setViewportSize({ width, height: 800 });
          await card.scrollIntoViewIfNeeded();
          await page.waitForTimeout(300);
          const name = `${status}-${width}-${theme}`;
          const { ratio, clipped } = await badge.evaluate(measure);
          results.push(`${name} contrast ${ratio.toFixed(2)}:1, clipped ${clipped}`);
          await page.screenshot({ path: join(out, name + ".png") });
          await card.screenshot({ path: join(out, "card-" + name + ".png") });
          assert.ok(ratio >= 4.5 && !clipped, results.at(-1));
        }
      }
    }
  } finally {
    writeFileSync(join(out, "operations.md"), results.join("\n\n") + "\n");
    await browser?.close();
    await server.close();
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
