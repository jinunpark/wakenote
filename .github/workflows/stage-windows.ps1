$ErrorActionPreference = "Stop"
$stage = New-Item -ItemType Directory -Force src-tauri/target/windows-runtime

function Download-Verified($url, $file, $sha256) {
    Invoke-WebRequest $url -OutFile $file
    if ((Get-FileHash $file).Hash -ne $sha256) { throw "Checksum mismatch for $file" }
}

$sherpa = 'sherpa-onnx-v1.13.3-win-x64-shared-MD-Release'
$hash = (Select-String -Path src-tauri/vendor/sherpa-rs-sys/checksum.txt -SimpleMatch "$sherpa.tar.bz2").Line.Split("`t")[1]
Download-Verified "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.13.3/$sherpa.tar.bz2" sherpa.tar.bz2 $hash
tar -xf sherpa.tar.bz2
if ($LASTEXITCODE) { throw "Sherpa extraction failed" }
foreach ($dll in 'sherpa-onnx-c-api.dll','onnxruntime.dll','onnxruntime_providers_shared.dll') {
    Copy-Item "$sherpa/lib/$dll" $stage
}

$vs = & "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$crt = Get-Item "$vs/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT" | Sort-Object FullName -Descending | Select-Object -First 1
foreach ($dll in 'vcruntime140.dll','vcruntime140_1.dll','msvcp140.dll','msvcp140_1.dll') {
    Copy-Item "$crt/$dll" $stage
}

$build = 'ffmpeg-N-130238-gbd505dec27-win64-lgpl'
Download-Verified "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-12-18-12-47/$build.zip" ffmpeg.zip 2662c7599119af29de8acbdecc9823e1053215be4337b7278c0c43a7183b0239
Expand-Archive ffmpeg.zip -DestinationPath .
Copy-Item "$build/bin/ffmpeg.exe" $stage
Copy-Item "$build/LICENSE.txt" "$stage/FFmpeg-LGPL.txt"
@"
This application uses FFmpeg ($build), copyright the FFmpeg developers,
under the GNU LGPL v3. See FFmpeg-LGPL.txt and https://ffmpeg.org/.
Build scripts: https://github.com/FFmpeg-Builds/FFmpeg-Builds
MP3 encoding uses LAME (libmp3lame), copyright the LAME project,
under the GNU LGPL. https://lame.sourceforge.io/
"@ | Set-Content "$stage/FFmpeg-NOTICE.txt"
