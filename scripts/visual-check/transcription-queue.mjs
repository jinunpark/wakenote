// Run against pnpm dev and an Edge instance with remote debugging enabled.
// Set PLAYWRIGHT_MODULE to the path of an installed Playwright module.
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const [endpoint, appUrl, output] = process.argv.slice(2);
assert(endpoint && appUrl && output, "Expected CDP URL, app URL and output directory");
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
const browser = await chromium.connectOverCDP(endpoint);
await mkdir(output, { recursive: true });
const results = [];
try {
  for (const width of [1100, 600]) {
    const context = await browser.newContext({ viewport: { width, height: 900 } });
    try {
      const page = await context.newPage();
      await page.goto(appUrl);
      const entry = page.getByRole("button", { name: "Transcription queue" });
      await entry.focus();
      assert(await entry.evaluate((button) => button === document.activeElement));
      await page.screenshot({ path: join(output, `capture-${width}.png`) });
      await entry.press("Enter");
      const heading = page.getByRole("heading", { name: "Transcription queue" });
      assert(await heading.evaluate((element) => element === document.activeElement));
      const queue = page.getByRole("region", { name: "Transcription queue" });
      await queue.getByText("11 waiting").waitFor();
      await queue.getByText("Processing").waitFor();
      assert.deepEqual(await queue.getByRole("listitem").allTextContents(),
        Array.from({ length: 11 }, (_, index) => `Recording ${index + 1}.wav`));
      await page.screenshot({ path: join(output, `queue-${width}.png`) });
      await page.setViewportSize({ width: width === 600 ? 1100 : 600, height: 900 });
      assert(await queue.evaluate((element) => element.scrollWidth <= element.clientWidth));
      await page.setViewportSize({ width, height: 900 });
      await page.getByRole("button", { name: /^Visible/ }).click();
      await page.getByRole("combobox", { name: "Filter by status" }).click();
      await page.getByRole("option", { name: "All statuses" }).click();
      await page.getByText("Morning voice memo.wav", { exact: false }).first().waitFor();
      await page.getByText("Could not read the audio file", { exact: false }).first().waitFor();
      const filter = page.getByRole("combobox", { name: "Filter by status" });
      await filter.press("Enter");
      await page.keyboard.press("Escape");
      assert(await filter.evaluate((element) => element === document.activeElement));
      await page.getByText("Morning voice memo.wav", { exact: false }).first().scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(output, `outcomes-${width}.png`) });
      results.push(`- ${width}px: keyboard entry and focus, FIFO waiting list, resize, completed and failed history, and Escape focus return passed.`);
    } finally {
      await context.close();
    }
  }
  await writeFile(join(output, "operations.md"), [
    "# Transcription queue visual checks", "",
    ...results, "",
    "The queue uses the app snapshot. Fixture captures cover a running job, 11 waiting jobs, and a failed and completed outcome.",
    "",
    `Command: node scripts/visual-check/transcription-queue.mjs ${endpoint} ${appUrl} ${output}`,
  ].join("\n"));
} finally {
  await browser.close();
}
