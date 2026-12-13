@echo off
setlocal EnableExtensions DisableDelayedExpansion
chcp 65001 >nul
title UDA Quest - Build Release
pushd "%~dp0"
if errorlevel 1 (
    echo LỖI: Không truy cập được thư mục dự án.
    pause
    exit /b 1
)

rem Cargo ghi tiến trình trực tiếp ra console; không xóa cache.
rem Theo packaging Windows upstream: CRT tĩnh; font, icon và logo được nhúng trong EXE.
rem Target MSVC cố định theo host để cache những lần build sau được tái sử dụng.
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command ^
 "$ErrorActionPreference = 'Stop'; $staged = $null; try {" ^
 "Write-Host '[1/3] Kiểm tra môi trường Rust/MSVC...';" ^
 "if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Không tìm thấy Cargo. Hãy cài Rust MSVC và mở lại terminal.' };" ^
 "if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) { throw 'Không tìm thấy rustc. Hãy kiểm tra bộ công cụ Rust.' };" ^
 "$version = & rustc -vV; if ($LASTEXITCODE -ne 0) { throw 'Không đọc được thông tin rustc.' };" ^
 "$hostLine = $version | Select-String '^host: (.+)$'; if (-not $hostLine) { throw 'Không xác định được target Rust.' };" ^
 "$target = $hostLine.Matches[0].Groups[1].Value; if ($target -notmatch '-pc-windows-msvc$') { throw 'Cần Rust target Windows MSVC và Visual Studio Build Tools C++/Windows SDK.' };" ^
 "if ($env:CARGO_ENCODED_RUSTFLAGS) { $env:CARGO_ENCODED_RUSTFLAGS = $env:CARGO_ENCODED_RUSTFLAGS + [char]31 + '-C' + [char]31 + 'target-feature=+crt-static' } else { $env:RUSTFLAGS = ($env:RUSTFLAGS + ' -C target-feature=+crt-static').Trim() };" ^
 "Write-Host '[2/3] Đang build Release. Tiến trình Cargo hiển thị bên dưới; lần đầu có thể lâu.';" ^
 "& cargo build --release --locked -p wordcraft --bin wordcraft --target $target; if ($LASTEXITCODE -ne 0) { throw 'Build thất bại. Xem lỗi Cargo phía trên; kiểm tra Rust, C++ Build Tools và Windows SDK.' };" ^
 "$metadata = & cargo metadata --locked --no-deps --format-version 1; if ($LASTEXITCODE -ne 0) { throw 'Không đọc được thư mục output của Cargo.' };" ^
 "$targetDir = ($metadata | ConvertFrom-Json).target_directory; $source = Join-Path $targetDir ($target + '\release\wordcraft.exe');" ^
 "if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw 'Build kết thúc nhưng không tìm thấy wordcraft.exe trong output Cargo.' };" ^
 "Write-Host '[3/3] Chuẩn bị runtime và cập nhật TEST/UDAQuest.exe...';" ^
 "$root = (Get-Location).Path; $testDir = Join-Path $root 'TEST'; [IO.Directory]::CreateDirectory($testDir) | Out-Null;" ^
 "Get-ChildItem -LiteralPath (Split-Path -Parent $source) -Filter '*.dll' -File | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $testDir -Force };" ^
 "foreach ($name in @('LICENSE','LICENSE-MIT','LICENSE-APACHE','NOTICE','ATTRIBUTION.md')) { $notice = Join-Path $root $name; if (Test-Path -LiteralPath $notice -PathType Leaf) { Copy-Item -LiteralPath $notice -Destination $testDir -Force } };" ^
 "if ($env:CRAFT_FONTS_DIR) { Get-ChildItem -Path (Join-Path $env:CRAFT_FONTS_DIR 'fonts\*\OFL.txt') -File -ErrorAction SilentlyContinue | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $testDir ('OFL-' + $_.Directory.Name + '.txt')) -Force } };" ^
 "$destination = Join-Path $testDir 'UDAQuest.exe'; $staged = Join-Path $testDir ('.UDAQuest-' + [Guid]::NewGuid().ToString('N') + '.exe');" ^
 "Copy-Item -LiteralPath $source -Destination $staged;" ^
 "if ([IO.File]::Exists($destination)) { [IO.File]::Replace($staged, $destination, $null) } else { [IO.File]::Move($staged, $destination) }; $staged = $null;" ^
 "Write-Host 'THÀNH CÔNG: TEST/UDAQuest.exe đã được cập nhật. Chạy TEST.bat để mở ứng dụng.' -ForegroundColor Green; exit 0;" ^
 "} catch { Write-Host ('LỖI: ' + $_.Exception.Message) -ForegroundColor Red; Write-Host 'EXE kiểm thử cũ, nếu có, được giữ nguyên. Nếu file đang bị khóa, hãy đóng UDA Quest rồi thử lại.'; exit 1 } finally { if ($staged -and [IO.File]::Exists($staged)) { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue } }"

set "questBuildExit=%ERRORLEVEL%"
if not "%questBuildExit%"=="0" echo BUILD không thành công. Đọc thông báo lỗi phía trên; TEST/UDAQuest.exe cũ không bị thay thế.
popd
pause
exit /b %questBuildExit%
