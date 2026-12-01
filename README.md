# Osmos

Osmos 是一个零玩家神经生态模拟。上千个质体在能量场中游泳，每个质体由一个随机循环网络控制。没有训练信号，只有能量、分裂、变异和死亡。

- 生产：<https://osmos-wine.vercel.app/>
- 渲染：PixiJS（WebGL）。仿真：Rust 编译到 WebAssembly。界面：SolidJS。

## 当前实现

- 最多 1200 个质体，1 个质体一个循环网络，`22-12-6`，498 个权重。
- 每个质体有独立基因组：权重、色相、体型、代谢、变异率、分裂阈值、推力。
- 每个质体最多 3 个结合。结合产生弹簧力，可以分享能量。
- 碰到更大的质体时会被持续吸取能量，并触发弹开反射；吸干则死亡。
- 结合、分享和攻击都消耗能量，三者都由循环网络的输出决定。
- 能量场为 160 × 160 网格，食物来自 10 个漂移热点，热点外只有微弱底噪。
- 质体用转向和推力移动，方向由循环网络控制，不再直线漂移。
- 摄取按比例而非按上限，场不会被子取空，种群和场能量自然平衡。
- 能量超过分裂阈值且年龄足够时分裂。子代继承一半能量和一份变异基因组。
- 能量耗尽或超过寿命时死亡，剩余能量回到场内。
- 没有适应度函数，没有回合，没有优胜者。网络只通过繁殖和变异改变。
- 地图边界环绕。移动、碰撞、场力和感知都使用最短环绕距离。

## 运行方式

安装 `wasm32-unknown-unknown` 目标。

```bash
rustup target add wasm32-unknown-unknown
```

安装 `wasm-pack`。

<https://wasm-bindgen.github.io/wasm-pack/>

编译 `osmos-wasm`。

```bash
cd osmos-wasm
wasm-pack build --out-dir ../osmos-web/osmos-wasm
```

安装依赖并启动 Web。

```bash
cd osmos-web
npm install
npm run dev
```

## 生产构建

```bash
cd osmos-web
npm run check
npm run build:all
```

`npm run check` 执行 TypeScript 类型检查和 Oxlint。`npm run build:all` 执行 `wasm-pack` 发布构建和 `wasm-opt`，然后由 Vite 生成 `dist/`。

## 质量检查

```bash
cd osmos-web
npm run check      # 类型、lint、格式
npm run quality    # 死代码、重复、复杂度
```

`AGENTS.md` 记录完整门禁和工具用法，`docs/architecture.md` 说明仿真约定。

## 部署

站点部署在 Vercel，不绑定自定义域名。构建配置在 `vercel.json`，构建脚本是 `scripts/vercel-build.sh`。

```bash
npx vercel@latest deploy --prod --scope jerryshell
```

细节见 `docs/release.md`。

## 无头运行

```bash
cargo run --release -p osmos-headless -- --ticks 7200 --report 600
```

参数：`--seed`、`--particles`、`--max-particles`、`--field`、`--ticks`、`--report`。

输出每行的列为 `tick,population,births,deaths,mean_energy,mean_age,field_energy,particle_energy`。

## 项目结构

- `osmos-core`：向量、环绕数学、随机数、基因组和循环网络
- `osmos-sim`：能量场、质体、密度网格、世界推进、快照
- `osmos-wasm`：WebAssembly ABI
- `osmos-headless`：无头运行和指标输出
- `osmos-web`：SolidJS 界面与 PixiJS 渲染

## 文档

- `docs/architecture.md`：世界、能量、网络、渲染和数据流
- `docs/verification.md`：构建、浏览器、性能和语言验证
- `docs/release.md`：发布门禁、部署和回滚
- `CHANGELOG.md`：版本更新记录
- `docs/i18n.md`：英语和简体中文国际化

## 开源协议

[MIT](LICENSE)
