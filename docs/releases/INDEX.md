# 发布索引

按版本号数值升序排列（资源管理器的字母序会把 1.5.0.10 排在 1.5.0.2 前面，以本表为准）。
文件名遵循官方 `rustdesk-<版本>-<架构>` 形式，每个版本一个目录，平台子目录分放。

| 版本 | 平台 | 文件 | SHA256 |
|---|---|---|---|
| 1.5.0.10 | Android arm64 | `android\rustdesk-1.5.0.10-aarch64.apk` | `743bf1972032a576…` |
| 1.5.0.10 | Windows x64 | `windows\rustdesk-1.5.0.10-x86_64.exe` | `45d019ab03c4fe9b…` |
| 1.5.0.11 | Docker amd64 | `docker\rustdesk-server-combined-1.5.0.11-x86_64.tar` | `697d3a89d2b096b6…` |
| 1.5.0.11 | Windows x64 | `windows\rustdesk-1.5.0.11-x86_64.exe` | `0780e164d3652f4f…` |
| 1.5.1.1 | Android arm64 | `android\rustdesk-1.5.1.1-aarch64.apk` | `4ce03e90260c034c…` |
| 1.5.1.1 | Docker amd64 | `docker\rustdesk-server-combined-1.5.1.1-x86_64.tar` | `7a9243058de2e098…` |
| 1.5.1.1 | Windows x64 | `windows\rustdesk-1.5.1.1-x86_64.exe` | `2f7b9499cd0cdf27…` |
| 1.5.1.2 | Android arm64 | `android\rustdesk-1.5.1.2-aarch64.apk` | `f12870cd9455b8bd…` |
| 1.5.1.2 | Docker amd64 | `docker\rustdesk-server-combined-1.5.1.2-x86_64.tar` | `1f9950b7fcdf8d04…` |
| 1.5.1.2 | Windows x64 | `windows\rustdesk-1.5.1.2-x86_64.exe` | `9db83305b17ba1de…` |
| 1.5.1.3 | Windows x64 | `windows\rustdesk-1.5.1.3-x86_64.exe` | `58594d3ca6b4b007…` |
| 1.5.1.4 | Windows x64 | `windows\rustdesk-1.5.1.4-x86_64.exe` | `9592d97acb42d171…` |
| 1.5.1.5 | Docker amd64 | `docker\rustdesk-server-combined-1.5.1.5-x86_64.tar.gz` | `6293746520eec3c8…` |
| 1.5.1.5 | Windows x64 | `windows\rustdesk-1.5.1.5-x86_64.exe` | `421482a7931bc266…` |
| 1.5.3.1 | Android arm64 | `android\rustdesk-1.5.3.1-aarch64.apk` | `bf5bad6be3485c3d…` |
| 1.5.3.1 | Windows x64 | `windows\rustdesk-1.5.3.1-x86_64.exe` | `b92bc0b1f0fe8990…` |
| 1.5.3.2 | Windows x64 | `windows\rustdesk-1.5.3.2-x86_64.exe` | `266748138f2e8ae3…` |
| 1.5.3.3 | Windows x64 | `windows\rustdesk-1.5.3.3-x86_64.exe` | `649ecb49ab012627…` |
| 1.5.3.4 | Android arm64 | `android\rustdesk-1.5.3.4-aarch64.apk` | `08fbd6387cd29a91…` |
| 1.5.3.4 | Windows x64 | `windows\rustdesk-1.5.3.4-x86_64.exe` | `639f2dd0fdd5ab7d…` |
| 1.5.3.5 | Android arm64 | `android\rustdesk-1.5.3.5-aarch64.apk` | `a7fe81871adeeb13…` |
| 1.5.3.5 | Windows x64 | `windows\rustdesk-1.5.3.5-x86_64.exe` | `eb62649f4bcf04ba…` |
| 1.5.5.2 | Android arm64 | `android\rustdesk-1.5.5.2-aarch64.apk` | `10964ddcd7f0943408203c4d50e0208f683b936ff2e532915d2e091112ed70f0` |
| 1.5.5.2 | Windows x64 | `windows\rustdesk-1.5.5.2-x86_64.exe` | `4df9fa52e1c2af40ecbd00604169ecaffd7fe416af1ca0e2b69dc982a411257a` |
| 1.5.5.3 | Windows x64 | `windows\rustdesk-1.5.5.3-x86_64.exe` | `7cfe2ba1b61de2a9de2adf34d0893601f975aced91a5fbdb58f8ea7d0e96cff6` |
| 1.5.5.4 | Windows x64 | `windows\rustdesk-1.5.5.4-x86_64.exe` | `8fb419085e6075b60599aa1b6f5a548d9b3376cc88dc721898e035165db47b2d` |
| 1.5.5.5 | Windows x64 | `windows\rustdesk-1.5.5.5-x86_64.exe` | `af5a651a189532d789d423cdc2f46d3ffd12d785dd049f46ddb1a7b8fe2d096e` |
| 1.5.5.5 | Android arm64 | `android\rustdesk-1.5.5.5-aarch64.apk` | `60e4d8fca33bcbeedba000f8f773becd26c404e54208794e641935bfade53853` |
| 1.5.5.6 | Windows x64 | `windows\rustdesk-1.5.5.6-x86_64.exe` | `ed8e9342f044dd46a07eb88255957aec8c07aaf45c0103b34750f05858474dd2` |
| 1.5.5.6 | Android arm64 | `android\rustdesk-1.5.5.6-aarch64.apk` | `afd2153788f65091bed182946aaca8acd464a7c747b20b5f7db7c07fc1420259` |

保留策略：最多 10 个版本，当前 10 个（1.5.0.8、1.5.0.9 已按策略移出索引，构建产物仍在 releases 目录内）。

未纳入版本索引的历史目录：`1.4.9-v0.1.0-github/`（1.4.9 首发包，保留原名）；`server/`（VPS 部署用的镜像归档，不属于客户端安装包）；`android/`、`windows/ssh/`（私密网络配置 JSON，不随安装包分发）。
