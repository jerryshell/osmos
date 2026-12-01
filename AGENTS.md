# AGENTS.md

Osmos 是零玩家神经生态模拟。仿真在 Rust 中，编译到 WebAssembly；界面用 Solid 2，渲染用 PixiJS。

## 修改前

1. 读 `docs/architecture.md`，确认世界、能量和快照的约定。
2. 看 `osmos-sim/src/world.rs` 的步进顺序：光照、扩散、感知、运动、代谢、死亡、分裂。
3. 能量守恒和确定性是硬约束，修改后必须通过 `cargo test`。

## 质量门禁

在仓库根目录按顺序执行。

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

在 `osmos-web` 下执行。

```bash
npm run check        # tsc + oxlint + oxfmt --check
npm run quality      # fallow：死代码、重复、复杂度
npm run build:all    # wasm-pack + vite build
npm run verify:ui    # agent-browser 驱动 Chrome
```

`npm run check` 和 `npm run quality` 都必须为 0 退出码。

## 工具

- **Fallow**（`fallow`）：代码库智能。死代码、未用依赖、重复代码、复杂度、架构和健康分。
  - `npm run quality:dead`：未用文件、导出、类型、依赖和未声明的二进制。
  - `npm run quality:dupes`：重复代码块。
  - `npm run quality:health`：函数复杂度、CRAP 和大函数。
  - 提交前审计改动：`npx fallow audit --base origin/master`。
  - 配置在 `osmos-web/.fallowrc.json`。忽略项要写理由，不要为过关随意加。
- **Oxlint**（`oxlint`）：Rust 实现的 lint。配置在 `osmos-web/.oxlintrc.json`，开启 correctness、suspicious、perf 和 import、jsx-a11y、unicorn。
- **Oxfmt**（`oxfmt`）：Rust 实现的格式化。配置在 `osmos-web/.oxfmtrc.json`。不要手写格式，交给它。
- **TypeScript 7**（`tsc`）：类型检查，作为原生编译器运行。
- **Vite 8**（Rolldown）：开发和构建。`server.warmup` 和 `optimizeDeps` 在 `osmos-web/vite.config.ts`。
- **agent-browser**：真实浏览器验证，`osmos-web/scripts/verify-ui.mjs`。
- **ui-sdk**：无样式、带无障碍行为的组件库。使用前读 `node_modules/@ui-sdk/solid/docs/llms.txt`。帮助面板按需加载，不要改成同步导入。
- **Bun**：可选的快速运行器。`bun scripts/verify-ui.mjs` 能跑同一脚本；包管理仍以 `package-lock.json` 和 npm 为准。

## 约定

- 不跳过、不注释掉质量门禁来让 CI 通过。先修问题，再降低阈值，并在提交信息里写明理由。
- 新增依赖前先跑 `npm run quality:dead`，确认没有现有包可用。
- 新增导出时确认有调用方；Fallow 会把无消费者的导出报为死代码。
- 函数超过 60 行或复杂度超过阈值时，先拆函数，不要改 `.fallowrc.json` 掩盖。
- 修改 `osmos-sim` 后重新生成 wasm 并跑浏览器验证：`npm run build:all && npm run verify:ui`。
- 提交信息用英文，正文说明改了什么和为什么。

## 目录

- `osmos-core`：向量、环绕数学、随机数、基因组和循环网络。
- `osmos-sim`：能量场、质体、密度网格、世界推进、快照。
- `osmos-wasm`：WebAssembly ABI。
- `osmos-headless`：无头运行和 CSV 输出。
- `osmos-web`：Solid 2 界面、PixiJS 渲染、质量工具配置。
