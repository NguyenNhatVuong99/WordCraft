@echo off
setlocal EnableExtensions DisableDelayedExpansion
chcp 65001 >nul
pushd "%~dp0"
if errorlevel 1 (
    echo LỖI: Không truy cập được thư mục dự án.
    pause
    exit /b 1
)
if not exist "TEST\UDAQuest.exe" (
    echo LỖI: Chưa có TEST\UDAQuest.exe. Hãy chạy BUILD.bat và chờ build thành công.
    popd
    pause
    exit /b 1
)
start "" /D "%CD%\TEST" "%CD%\TEST\UDAQuest.exe"
if errorlevel 1 (
    echo LỖI: Không mở được UDA Quest. Kiểm tra quyền truy cập, phần mềm bảo mật hoặc chạy lại BUILD.bat.
    popd
    pause
    exit /b 1
)
popd
exit /b 0
