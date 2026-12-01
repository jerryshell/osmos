# 验证

## 构建检查

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd osmos-web
npm run check
npm run build:all
```

当前结果。

- Rust 测试 17 个通过。core 9 个，sim 8 个。
- 格式检查、Clippy、TypeScript 和 Oxlint 通过。
- 测试覆盖：能量守恒、数量上限、确定性、分裂、扩散守恒、环形索引和基因组变异。

## 浏览器

```bash
CHROME_PATH=/usr/bin/google-chrome VERIFY_SECONDS=8 npm run verify:ui
CHROME_PATH=/usr/bin/google-chrome VERIFY_INTERACTIONS=1 npm run verify:ui
```

- 桌面 1280 × 800 和手机 390 × 844 加载无页面错误。
- 暂停、继续、1×、2×、4×、重置和语言切换可用。
- 点击质体后检查面板显示能量、年龄、色相、代谢、变异率、分裂阈值、推力和摄取。
- 手机下按钮不小于 44 px。
- `agent-browser` 驱动系统 Chrome，无头模式使用软件渲染，帧率不能代表真实设备。真实 GPU 帧率未验证。

## 性能

- 仿真步进在无头 Chromium 中为 1.18 ms 每步（500 个质体）和 2.4 ms 每步（1400 个质体）。
- 一帧最多推进 4 步，因此 4× 速度大约需要 10 ms 仿真时间。
- 渲染开销由 PixiJS 和 WebGL 决定，未在真实 GPU 上测量。

## 体积

- wasm 54.06 KB，gzip 22.39 KB。
- 入口 JavaScript 62.85 KB，gzip 24.43 KB。Solid 2 运行时比 1.x 大。
- 全部 JavaScript 587.57 KB，gzip 179.73 KB。PixiJS 和 Solid 2 占大部分。
- CSS 4.47 KB，gzip 1.52 KB。
- `dist/` 共 696 KB。

## 语言

- 中文界面使用 `html lang=zh-Hans`，HUD 显示 `数量`，URL 写入 `lang=zh`。
- 英文界面使用 `html lang=en`，HUD 显示 `POPULATION`，URL 写入 `lang=en`。
- 语言切换后页面错误为 0。

## 持续集成

GitHub Actions 运行格式检查、Clippy、测试、wasm 构建、类型检查、Lint、Web 构建、浏览器验证和交互验证。

- 工作流：`.github/workflows/ci.yml`
- 运行：<https://github.com/jerryshell/osmos/actions>

## 线上

<https://osmos-wine.vercel.app/>

生产站点部署在 Vercel，版本 `v3.0.0`，不绑定自定义域名。旧站点 <https://osmos.jerryshell.eu.org/> 仍在 1Panel。

## 未验证

- Safari 真机、真实移动网络和触摸操作。
- 真实 GPU 上的 60 fps 目标。
- Vercel 回滚演练。
