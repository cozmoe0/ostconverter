@echo off
setlocal
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 ( echo VCVARS FAILED & exit /b 1 )
set ROOT=%~dp0libpff-20231205
set ZLIB=%~dp0zlib
set OUT=%~dp0build64
if not exist "%OUT%" mkdir "%OUT%"
cd /d "%OUT%"

set INC=-I"%ROOT%\include" -I"%ROOT%\common" -I"%ROOT%\libcerror" -I"%ROOT%\libcthreads" -I"%ROOT%\libcdata" -I"%ROOT%\libclocale" -I"%ROOT%\libcnotify" -I"%ROOT%\libcsplit" -I"%ROOT%\libuna" -I"%ROOT%\libcfile" -I"%ROOT%\libcpath" -I"%ROOT%\libbfio" -I"%ROOT%\libfcache" -I"%ROOT%\libfdata" -I"%ROOT%\libfdatetime" -I"%ROOT%\libfguid" -I"%ROOT%\libfwnt" -I"%ROOT%\libfmapi" -I"%ROOT%\libpff" -I"%ZLIB%"

set DEF=-D_CRT_SECURE_NO_DEPRECATE -DHAVE_LOCAL_LIBCERROR -DHAVE_LOCAL_LIBCTHREADS -DHAVE_LOCAL_LIBCDATA -DHAVE_LOCAL_LIBCLOCALE -DHAVE_LOCAL_LIBCNOTIFY -DHAVE_LOCAL_LIBCSPLIT -DHAVE_LOCAL_LIBUNA -DHAVE_LOCAL_LIBCFILE -DHAVE_LOCAL_LIBCPATH -DHAVE_LOCAL_LIBBFIO -DHAVE_LOCAL_LIBFCACHE -DHAVE_LOCAL_LIBFDATA -DHAVE_LOCAL_LIBFDATETIME -DHAVE_LOCAL_LIBFGUID -DHAVE_LOCAL_LIBFWNT -DHAVE_LOCAL_LIBFMAPI

echo === compiling ===
cl /nologo /c /MD /O2 %DEF% %INC% "%ROOT%\libcerror\*.c" "%ROOT%\libcthreads\*.c" "%ROOT%\libcdata\*.c" "%ROOT%\libclocale\*.c" "%ROOT%\libcnotify\*.c" "%ROOT%\libcsplit\*.c" "%ROOT%\libuna\*.c" "%ROOT%\libcfile\*.c" "%ROOT%\libcpath\*.c" "%ROOT%\libbfio\*.c" "%ROOT%\libfcache\*.c" "%ROOT%\libfdata\*.c" "%ROOT%\libfdatetime\*.c" "%ROOT%\libfguid\*.c" "%ROOT%\libfwnt\*.c" "%ROOT%\libfmapi\*.c" "%ROOT%\libpff\*.c" "%ZLIB%\*.c"
if errorlevel 1 ( echo COMPILE FAILED & exit /b 1 )
echo === archiving ===
lib /nologo /OUT:libpff.lib *.obj
if errorlevel 1 ( echo LIB FAILED & exit /b 1 )
echo === DONE ===
dir libpff.lib
