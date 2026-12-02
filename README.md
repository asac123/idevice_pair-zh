# idevice_pair 中文版

生成 iPhone / iPad 配对文件的跨平台图形界面工具，支持 USB 和 Wi-Fi 配对。

> 本项目是 [jkcoxson/idevice_pair](https://github.com/jkcoxson/idevice_pair) 的中文版：仅将界面翻译为简体中文，功能与原版完全一致。感谢原作者 jkcoxson。

## 功能

- **USB 和 Wi-Fi 设备**：usbmuxd 设备自动出现；iOS 27 及更高版本的设备无需数据线即可通过网络配对，Apple TV 也可以
- **配对文件**：在两种传输方式上创建 Lockdown 或远程配对（RPPairing）文件
- **两种去向**：保存到磁盘，或通过 AFC 直接写入应用的 Documents 目录
- **验证**：检查刚创建的文件是否真的可用
- **设备状态**：开发者模式和无线调试（通过 USB 启用，之后可通过 Wi-Fi 连接设备）

已知配对文件位置的应用：

- [SideStore](https://github.com/SideStore/SideStore)
- [LiveContainer+SideStore](https://github.com/LiveContainer/LiveContainer)
- [StikDebug](https://github.com/StephenDev0/StikDebug)
- [SparseBox](https://github.com/spadaria/SparseBox)
- [Feather](https://github.com/khcrysalis/Feather)
- [Protokolle](https://github.com/khcrysalis/Protokolle)
- [Antrag](https://github.com/khcrysalis/Antrag)
- [KSign](https://github.com/Nyasami/Ksign)
- [EnsWilde](https://github.com/YangJiiii/EnsWilde)
- [Reynard Browser](https://github.com/minh-ton/reynard-browser)
- [Auto Capture](https://apps.apple.com/us/app/dev-auto-capture/id6755616902)
- [StosDebug](https://github.com/stossy11/StosDebug)
- [StikStore](https://stikstore.app/)

## 下载

在 [Releases](../../releases) 页面下载对应平台的安装包：

- **Windows**：`idevice_pair--windows-x86_64.exe`
- **macOS**：`idevice_pair--macos-universal.dmg`（通用版，Intel 和 Apple Silicon 都能用）
- **Linux**：`idevice_pair--linux-x86_64.AppImage` / `idevice_pair--linux-aarch64.AppImage`

## 环境要求

- **macOS / Linux / Windows**，USB 设备需要安装 usbmuxd
- **一台 iOS / iPadOS 设备**，已设置锁屏密码
- **Rust**，仅从源码编译时需要

## 安装

### macOS
1. 下载 [idevice_pair macOS 版](../../releases/latest/download/idevice_pair--macos-universal.dmg)
2. 打开磁盘映像，把 `idevice_pair` 拖到 `应用程序`

### Windows
1. 安装 [iTunes](https://apple.com/itunes/download/win64)
2. 下载 [idevice_pair Windows 版](../../releases/latest/download/idevice_pair--windows-x86_64.exe)

### Linux
1. 安装 usbmuxd：
   ```bash
   sudo apt install -y usbmuxd
   ```
2. 下载对应架构的 AppImage 并添加执行权限：
   - [x86_64](../../releases/latest/download/idevice_pair--linux-x86_64.AppImage)
   - [AArch64](../../releases/latest/download/idevice_pair--linux-aarch64.AppImage)

### 从源码编译
```bash
git clone https://github.com/asac123/idevice_pair-zh.git
cd idevice_pair-zh
cargo run --release
```

## 使用

### 通过 USB

1. 连接设备，询问时点按「信任」
2. 从设备下拉框中选择设备
3. 选择 `Lockdown` 或 `远程配对`，然后点 `加载` 或 `创建`
   - 远程配对需要 iOS 17.4 或更高版本；Lockdown 在所有版本上都可用
   - Lockdown 会复用 usbmuxd 已保存的配对记录，没有时才重新配对
   - 配对时请保持设备解锁并停留在主屏幕
4. 点 `保存到文件…`，或点某个应用的名字把文件直接写入该应用

usbmuxd 通过 Wi-Fi 发现的设备已经配对过，也会出现在下拉框中，用法和有线连接一样，不用插线。

### 通过 Wi-Fi 配对 iPhone / iPad

需要 iOS 27 或更高版本，设备和电脑在同一网络。

1. 点 `通过 Wi-Fi 配对`
2. 在设备上选择这台电脑
3. 把 idevice_pair 显示的验证码输入设备
4. 设备会在应用打开期间一直留在下拉框中

远程配对只保留在内存中，重启后需要重新配对。Wi-Fi 配对生成的 RPPairing 记录会在设备页面自动加载。这种传输方式不支持 Lockdown 配对；要获取 Lockdown 配对文件，请通过 usbmuxd 连接。

### 通过 Wi-Fi 配对 Apple TV

1. 在 Apple TV 上进入手动远程配对模式：设置 > 遥控器与设备 > 遥控器 App 与设备。
2. 从设备下拉框中选择 Apple TV
3. 输入 Apple TV 上显示的验证码
4. Apple TV 会在应用打开期间一直作为已配对设备留在下拉框中

## 常见问题

### 检测不到设备
- 检查设备是否已连接并信任，或重新连接
- Linux 上请确认 usbmuxd 服务正在运行

### 无线配对不显示这台电脑
- 双方必须在同一网络，且 mDNS 未被屏蔽
- 只有 iOS 27 及更高版本能从设备端发起配对
- Apple TV 请先确认已打开手动配对模式

### 配对文件在应用里用不了
- 检查应用需要的是哪种配对文件
- 重新创建一个，并用 `验证` 确认它能用

## 参与贡献

欢迎提交 Issue、功能建议或 Pull Request。

## 许可证

MIT（沿用原项目）
