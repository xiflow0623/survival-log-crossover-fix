# 生存日志 Survival Log · Mac CrossOver 白屏修复

在 Mac 上用 CrossOver 玩《生存日志》（Survival Log，Steam 4164790），**场景出来了，菜单和按钮却是一整片白**——这个仓库修的就是这个。

![](docs/menu.png)

## 为什么白屏

游戏的菜单、按钮、弹框不是游戏画面本身，是盖在上面的一层**内嵌网页**（Vuplex 3D WebView）。这层网页默认用「GPU 共享纹理」把自己贴到游戏画面上，CrossOver 的图形层不支持这一招，贴不上，就只剩一片白。

解法是让这层网页**改用 CPU 画**，它有一个现成的启动参数：

```
--vx-accelerated-paint-disabled=true
```

游戏不让玩家给网页进程加参数，所以这里放一个 7KB 的小替身：游戏去启动网页进程时，先启动的是替身，替身把原来的参数一个不改地转给真身，末尾补上这一个。

## 先看一眼：图形要选 DXMT

CrossOver 里选中装 Steam 的那个容器，右边栏「图形」选 **DXMT**。

选「自动」或 **D3DMetal** 时，装了下面的替身也还是白屏（2026-12-05 在同一台机器上对照过：DXMT 正常，自动和 D3DMetal 都白）。

## 怎么装（五步，两分钟）

1. 到右边 **Releases** 下载 `survival-log-crossover-fix.zip`，解开得到一个文件：`Vuplex WebView.vuplex`
2. 找到游戏文件夹：CrossOver 里打开 Steam → 库里右键《生存日志》→ **管理 → 浏览本地文件**
3. 依次进入 `SurvivalLog_Data` → `Plugins` → `x86_64` → `VuplexWebViewChromium`
4. 把里面原来的 `Vuplex WebView.vuplex` **改名**为 `Vuplex WebView.vuplex.real`（只在末尾加 `.real`，别的一个字不动）
5. 把第 1 步下载的 `Vuplex WebView.vuplex` 放进这个文件夹，重开游戏

改完这个文件夹里应该是这样：

```
Vuplex WebView.vuplex        ← 替身，7 KB
Vuplex WebView.vuplex.real   ← 原来的，1.7 MB
（其他文件不动）
```

## 装了还是白屏

按这个顺序查：

1. 容器的「图形」是不是 **DXMT**（见上面）。
2. 文件夹里是不是正好这两个名字和大小：`Vuplex WebView.vuplex`（约 7 KB）、`Vuplex WebView.vuplex.real`（约 1.7 MB）。访达可能藏了后缀，或者解压出来的文件名多了个「 2」；选中文件按 ⌘I 能看到完整名字。
3. CrossOver 版本。这里测的是 26.3，更早的版本自带的图形层不一样，没测过。

三样都对还是白，欢迎开 issue，带上 CrossOver 版本、芯片型号和那个文件夹的截图。

## 还原

删掉替身，把 `.real` 改回原名。或者在 Steam 里「验证游戏文件完整性」。

## 游戏更新以后

Steam 更新可能把替身换回原版，白屏会回来。这时文件夹里那个 `Vuplex WebView.vuplex` 已经是**新的真身**：先把旧的 `.real` 删掉，再把它改名成 `.real`，最后重新放替身。

## 测试环境

- Apple M4 · macOS 27.2.1 · CrossOver 26.3 · 瓶子 Windows 10 · 图形选 DXMT（CrossOver 自带的版本，不用另外装）
- 游戏版本 1.1.22650
- 只测过这一台机器。你的环境不一样，可能结果也不一样，欢迎开 issue 说一声。

## 它做了什么、没做什么

- 源码在 [`src/vxwrap.rs`](src/vxwrap.rs)，八十来行，只用了 Windows 系统自带的 kernel32：找到自己的路径 → 启动 `.real` 并加一个参数 → 等它退出、把退出码带回去
- **不联网，不读写任何文件，不改注册表，不碰存档**
- 可以自己编译：装好 Rust 和 `x86_64-pc-windows-msvc` 目标，跑 `sh build.sh`
- 发布的文件 SHA-256：`127718041d91e1ab39a0f2f17e4c0f57391037995e22d4da44c39c89abcede27`

## 致谢

这个参数是从 [Runeon](https://runeon.app) 对这款游戏的兼容配置里学来的，它原生就给这游戏加了这一招，我只是把同样的事搬到 CrossOver 上。网页层来自 Vuplex 3D WebView。

非官方修复，跟游戏开发商、CrossOver、Runeon 都没有关系。

---

**English:** Survival Log shows a white screen under CrossOver on macOS because its UI is a Vuplex WebView overlay that tries GPU shared-texture painting. This repo ships a tiny Windows stub that launches the real `Vuplex WebView.vuplex` with `--vx-accelerated-paint-disabled=true` (CPU paint). Rename the original to `Vuplex WebView.vuplex.real`, drop the stub in as `Vuplex WebView.vuplex`. Source in `src/vxwrap.rs`, MIT.
