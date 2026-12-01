# 发布检查

## 当前状态

- 生产版：<https://osmos-wine.vercel.app/>，`v2.0.1`。
- 预览版：每次部署生成独立 URL，默认受登录保护。
- 站点托管：Vercel 项目 `osmos`，团队 `jerryshell`，计划 Hobby。不绑定自定义域名。
- 旧托管：1Panel 站点类型 `static`，内容在 `/www/sites/osmos.jerryshell.eu.org/index/`，<https://osmos.jerryshell.eu.org/> 仍指向它。
- 线上构建：wasm 107.69 KB，JavaScript 38.34 KB。
- CI：已通过。
- 浸泡：600 秒桌面 8× 通过，`v2.0.0` 记录。
- 跨浏览器：Firefox 通过，WebKit 功能通过但帧率低于 60，`v2.0.0` 记录。

## 发布门禁

按顺序执行。

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd osmos-web
npm run check
npm run build:all
```

浏览器验证。

```bash
CHROME_PATH=/usr/bin/google-chrome VERIFY_SECONDS=60 npm run verify:ui
CHROME_PATH=/usr/bin/google-chrome VERIFY_INTERACTIONS=1 npm run verify:ui
```

单场景浸泡。

```bash
CHROME_PATH=/usr/bin/google-chrome VERIFY_SECONDS=600 VERIFY_CASE=desktop-8x npm run verify:ui
```

跨浏览器冒烟。

```bash
npx playwright install firefox webkit
VERIFY_SECONDS=5 VERIFY_BROWSER=firefox VERIFY_CASE=mobile-1x npm run verify:ui
VERIFY_SECONDS=5 VERIFY_BROWSER=webkit VERIFY_CASE=mobile-1x npm run verify:ui
```

## 部署

构建在 Vercel 上执行。`vercel.json` 指定安装命令、构建命令和输出目录 `osmos-web/dist`。`scripts/vercel-build.sh` 在缺少工具链时安装 Rust、`wasm32-unknown-unknown` 目标和 `wasm-pack`。

```bash
npx vercel@latest link --scope jerryshell   # 仅首次
npx vercel@latest deploy --prod --scope jerryshell
```

本地可复现同一构建。

```bash
bash scripts/vercel-build.sh
```

发布前执行发布门禁。发布后检查首页、场景切换和语言切换。失败时在 Vercel 中选择上一个正常部署回滚；如需回到旧托管，访问 <https://osmos.jerryshell.eu.org/>。

## 未验证

- Safari 真机和真实移动网络。
- Vercel 回滚演练。
- WebKit 的 60 fps 目标。
