@echo off
setlocal EnableExtensions
rem Builds larp.exe for a modern desktop CPU (x86-64-v3: AVX2, FMA, BMI2; every Intel since
rem Haswell and AMD since Zen 1, e.g. an i5-12400F) with whole-program (fat) LTO, into the usual
rem target\release, so play-rx5700xt.cmd runs it as before.
rem
rem The layer's frame is bound by the CPU (about 160 ms of its work a street frame on an
rem i3-10105: binds and indirect draws), which is where these help. The build takes much longer
rem than the plain one, and the exe does NOT run on a CPU without AVX2.
rem
rem Usage: build-rx5700xt.cmd           (fat LTO + x86-64-v3)
rem        build-rx5700xt.cmd thin      (thin LTO as before, only x86-64-v3)
rem Back to the plain build: cargo build --release -p larp

set "HERE=%~dp0"
cd /d "%HERE%"
if exist "target\release\larp.exe" if not exist "target\release\larp.plain.exe" copy /y "target\release\larp.exe" "target\release\larp.plain.exe" >nul

set "RUSTFLAGS=-C target-cpu=x86-64-v3"
if /i not "%~1"=="thin" (
  set "CARGO_PROFILE_RELEASE_LTO=fat"
  set "CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1"
)
cargo build --release -p larp
exit /b %ERRORLEVEL%
