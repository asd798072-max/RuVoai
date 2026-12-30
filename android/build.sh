#!/usr/bin/env bash
# Builds target/ruvoai.apk. Needs the Android SDK (platform 35, build tools 35), an NDK, a JDK and Rust.
#   ANDROID_JAR   .../platforms/android-35/android.jar
#   BUILD_TOOLS   .../build-tools/35.0.0
#   NDK           .../ndk/<version>
#   ABIS          "arm64-v8a" by default; also armeabi-v7a, x86_64
#   KEYSTORE, KEYSTORE_PASS   optional signing key; a temporary debug key is generated if absent
set -euo pipefail
cd "$(dirname "$0")/.."
out=$PWD/target/apk; mkdir -p "$out"; rm -rf "$out/stage" "$out/classes" "$out/dex"; mkdir -p "$out/stage" "$out/classes" "$out/dex"
bin=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin
for abi in ${ABIS:-arm64-v8a}; do
  case $abi in
    arm64-v8a) t=aarch64-linux-android; c=$t;;
    armeabi-v7a) t=armv7-linux-androideabi; c=armv7a-linux-androideabi;;
    x86_64) t=x86_64-linux-android; c=$t;;
    *) echo "Unknown ABI $abi"; exit 1;;
  esac
  u=${t//-/_}; U=${u^^}
  env "CC_$u=$bin/${c}26-clang" "CXX_$u=$bin/${c}26-clang++" "AR_$u=$bin/llvm-ar" "CXXSTDLIB_$u=c++_static" "CARGO_TARGET_${U}_LINKER=$bin/${c}26-clang" \
    "CARGO_TARGET_${U}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-lc++_static -C link-arg=-lc++abi -C link-arg=-Wl,-z,defs" \
    cargo rustc --release --lib --crate-type cdylib --target "$t"
  mkdir -p "$out/stage/lib/$abi"; cp "target/$t/release/libreal.so" "$out/stage/lib/$abi/"
done
javac -nowarn -source 11 -target 11 -classpath "$ANDROID_JAR" -d "$out/classes" android/java/app/real/studio/*.java
"$BUILD_TOOLS/d8" --release --min-api 26 --lib "$ANDROID_JAR" --output "$out/dex" $(find "$out/classes" -name '*.class')
"$BUILD_TOOLS/aapt2" compile --dir android/res -o "$out/res.zip"
"$BUILD_TOOLS/aapt2" link -I "$ANDROID_JAR" --manifest android/AndroidManifest.xml -o "$out/raw.apk" "$out/res.zip"
cp "$out/dex/classes.dex" "$out/stage/"; (cd "$out/stage" && zip -qr "$out/raw.apk" classes.dex lib)
"$BUILD_TOOLS/zipalign" -f -p 4 "$out/raw.apk" "$out/aligned.apk"
if [ "${UNSIGNED_ONLY:-0}" = 1 ]; then exit 0; fi
if [ -z "${KEYSTORE:-}" ]; then
  KEYSTORE=$out/debug.keystore
  KEYSTORE_PASS=android
  if [ ! -f "$KEYSTORE" ]; then
    keytool -genkeypair -noprompt \
      -keystore "$KEYSTORE" \
      -storepass "$KEYSTORE_PASS" -keypass "$KEYSTORE_PASS" \
      -alias ruvoai \
      -dname "CN=RuVoai Debug" \
      -keyalg RSA -keysize 2048 -validity 1 >/dev/null
  fi
fi
: "${KEYSTORE_PASS:?KEYSTORE_PASS must be set when KEYSTORE is provided}"
export KEYSTORE_PASS
"$BUILD_TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-pass env:KEYSTORE_PASS --out target/ruvoai.apk "$out/aligned.apk"
"$BUILD_TOOLS/apksigner" verify target/ruvoai.apk && ls -la target/ruvoai.apk
