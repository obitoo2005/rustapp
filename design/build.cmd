@echo off
setlocal
for /f "tokens=*" %%V in ('"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath') do set "VSROOT=%%V"
if not defined VSROOT exit /b 1
call "%VSROOT%\VC\Auxiliary\Build\vcvars64.bat" || exit /b 1
cl /nologo /std:c++20 /O2 /MD /W4 /permissive- /utf-8 /c design\desktop.cpp /Fo"%OUT_DIR%\desktop.obj" || exit /b 1
lib /nologo /out:"%OUT_DIR%\island_design.lib" "%OUT_DIR%\desktop.obj"
