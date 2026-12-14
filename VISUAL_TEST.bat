@echo off
setlocal
cd /d "%~dp0"
py tools\visual\compare.py --reference tests\visual\reference --actual tests\visual\actual --output tests\visual\diff
exit /b %errorlevel%
