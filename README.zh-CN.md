# RustDesk VLESS / SSH

[English](README.md)

鍩轰簬 RustDesk 1.5.5 瀹㈡埛绔拰 RustDesk Server 1.1.17 鐨勫垎鏀増鏈€傚鎴风鍙互閫氳繃
SSH 闅ч亾鎴?VLESS锛圱CP+TLS 鎴?REALITY锛夎繛鎺?RustDesk ID / 涓户鏈嶅姟鍣紝缃戠粶璁剧疆
鍙互瀵煎嚭涓?JSON 鏂囦欢锛屼篃鍙互浠?JSON 鏂囦欢瀵煎叆銆?
褰撳墠鐗堟湰锛歔1.5.5.7](https://github.com/dty2095485/rustdesk-ssh-vless/releases/tag/v1.5.5.7)

## 涓嬭浇

瀹夎鍖呭湪 [Releases](https://github.com/dty2095485/rustdesk-ssh-vless/releases) 椤甸潰锛?
- **Windows x64**锛氬崟鏂囦欢瀹夎绋嬪簭銆傛湭绛惧悕锛岃繍琛屾椂鍙兘鍑虹幇瀹夊叏璀﹀憡銆?- **Android ARM64**锛欰PK銆備娇鐢?REALITY 闇€瑕?Android 7锛圓PI 24锛夊強浠ヤ笂銆?
Windows x64 鍜?Android arm64-v8a 閮藉凡鏇存柊鍒?1.5.5.7銆?
瀹夎鍖呬笉鍐呯疆浠讳綍鏈嶅姟鍣ㄥ湴鍧€銆佸瘑閽ユ垨 SSH 鍑嵁銆傚畨瑁呭悗璇疯嚜琛屽～鍐欙紝鎴栧鍏ョ綉缁滈厤缃?JSON 鏂囦欢銆?
## 鐩綍缁撴瀯

| 璺緞 | 鍐呭 |
|---|---|
| `client/` | Windows / Android 瀹㈡埛绔細Rust 鏍稿績鍜?Flutter 鐣岄潰锛屾敮鎸?SSH銆乂LESS TCP+TLS銆丷EALITY 鍙?JSON 瀵煎叆瀵煎嚭 |
| `server/` | `hbbs`銆乣hbbr` 浠ュ強 `hbvless` / `hbssh` 缃戝叧锛沗server/docker-combined/` 鐢ㄤ簬鏋勫缓鍖呭惈鍏ㄩ儴鏈嶅姟鐨勫崟涓€闀滃儚 |
| `installer/` | Windows 鍗曟枃浠跺畨瑁呯▼搴忕殑婧愮爜 |
| `deploy/vps/` | 浠呬娇鐢?REALITY 鐨勬湇鍔″櫒閮ㄧ讲绀轰緥 |
| `build_installer.ps1`銆乣build_apk.ps1` | 鎵撳寘鍏ュ彛锛涘畠浠皟鐢?`scripts/build/` 涓殑鑴氭湰锛岃鐩綍鏈寘鍚湪鏈粨搴撲腑 |

## 缂栬瘧

Windows锛堝湪 `client/` 鐩綍涓嬶紝闇€瑕?Visual Studio Build Tools銆乿cpkg 鍜?Flutter锛夛細

```
cargo build --release --lib --features flutter
cd flutter
flutter build windows --release
```

Android锛氬湪 Linux 鎴?WSL 涓敤 `cargo ndk --platform 21 --target aarch64-linux-android build --release --features flutter,hwcodec --lib`
浜ゅ弶缂栬瘧 Rust 鏍稿績锛屽鍒跺埌 `flutter/android/app/src/main/jniLibs/arm64-v8a/librustdesk.so`锛?鍐嶈繍琛?`flutter build apk --release --target-platform android-arm64 --split-per-abi`銆?Xray 鏍稿績鐜板湪璺戝湪瀹㈡埛绔繘绋嬪唴锛歐indows 鐢?`scripts/build/prepare_libxray.ps1` 鍙栧畼鏂?`libXray.dll`锛孉ndroid 鐢?`scripts/build/build_libxray_android.sh` 浠庡悓涓€浠?libXray 婧愮爜
浜ゅ弶缂栬瘧鍑?c-shared 鐨?`libxraycore.so`锛涗袱鑰呴兘閫氳繃 `CGoInvoke` C ABI 璋冪敤锛屼笉鍐嶉殢鍖?鍒嗗彂 `xray.exe` 鎴栧彲鎵ц鐨?`libxray.so`銆?
## 闅愮

閮ㄧ讲鏂囦欢涓殑鍦板潃銆佸煙鍚嶃€佸瘑閽ュ拰 ID 閮芥槸鍗犱綅绗︼紙`203.0.113.x`銆乣example.com`銆?`REPLACE_WITH_...`锛夛紝閮ㄧ讲鍓嶈鏇挎崲涓鸿嚜宸辩殑鍊笺€備笉瑕佹妸鐪熷疄鐨勭綉缁滈厤缃枃浠舵垨瀵嗛挜鎻愪氦鍒颁粨搴撱€?
## 璁稿彲璇?
AGPL-3.0锛屼笌涓婃父 [RustDesk](https://github.com/rustdesk/rustdesk) 鍜?[RustDesk Server](https://github.com/rustdesk/rustdesk-server) 鐩稿悓銆?