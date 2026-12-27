param([switch]$Unsigned)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$s=$env:ANDROID_HOME
$bt="$s\build-tools\35.0.0"
$jar="$s\platforms\android-34\android.jar"
if (!$Unsigned) { $env:JAVA_HOME="C:\Program Files\Android\Android Studio\jbr" }
$env:Path="$env:JAVA_HOME\bin;$bt;$env:Path"
$env:CARGO_HOME="$PWD\.cargo-cache"
$ndk="$s\ndk\28.2.13676358\toolchains\llvm\prebuilt\windows-x86_64\bin"
function Invoke-Checked { $params=$args[1..($args.Length-1)]; & $args[0] @params; if($LASTEXITCODE -ne 0){throw "$($args[0]) failed"} }
foreach($arch in 'x86_64','aarch64'){
 $abi=if($arch -eq 'aarch64'){'arm64-v8a'}else{'x86_64'}
 $target="$arch-linux-android"
 $key=$target.ToUpper().Replace('-','_')
 Set-Item "env:CARGO_TARGET_${key}_LINKER" "$ndk\clang.exe"
 Set-Item "env:CARGO_TARGET_${key}_RUSTFLAGS" "-C link-arg=--target=${target}26 -C link-arg=-Wl,-z,max-page-size=16384"
 Invoke-Checked cargo build --locked --release --target $target
 New-Item -ItemType Directory -Force "out\lib\$abi" | Out-Null
 Copy-Item "target\$target\release\libcrease.so" "out\lib\$abi"
}
New-Item -ItemType Directory -Force out/classes | Out-Null
$endpoint=$env:CREASE_LIVE_URL
if(!$endpoint -and (Test-Path out/live-url.txt)){$endpoint=(Get-Content out/live-url.txt -Raw).Trim()}
if($endpoint -and $endpoint -notmatch '^https://[a-zA-Z0-9.-]+$'){throw 'Invalid live origin'}
"package io.crease.local; final class Endpoint {static final String URL=`"$endpoint`";}"|Set-Content out/Endpoint.java -Encoding ascii
Invoke-Checked javac -source 8 -target 8 -classpath $jar -d out/classes android/Main.java android/PosterProvider.java out/Endpoint.java
Invoke-Checked jar cf out/bridge.jar -C out/classes .
Invoke-Checked d8.bat --lib $jar --min-api 26 --output out out/bridge.jar
Invoke-Checked aapt2 compile --dir android/res -o out/resources.zip
Invoke-Checked aapt2 link -o out/base.apk -I $jar --manifest android/AndroidManifest.xml -A assets out/resources.zip
Invoke-Checked jar uf out/base.apk -C out classes.dex -C out lib
Invoke-Checked zipalign -f 4 out/base.apk out/aligned.apk
if ($Unsigned) { return }
Invoke-Checked apksigner.bat sign --ks "$HOME\.android\debug.keystore" --ks-pass pass:android --key-pass pass:android --out Crease.apk out/aligned.apk
Invoke-Checked apksigner.bat verify --verbose Crease.apk
