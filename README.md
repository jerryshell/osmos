# Osmos

Osmos 是一个零玩家神经生态模拟。最多 1200 个质体在环绕地图上觅食、结合和互相吸取能量。每个质体由一个随机循环网络控制，没有训练信号和适应度函数。

线上：<https://osmos-wine.vercel.app/>

技术栈：仿真为 Rust 编译到 WebAssembly，界面为 Solid 2，渲染为 PixiJS 8。

## 机制

- 食物来自 10 个漂移热点，热点外只有微弱底噪，静止会饿死。
- 网络输入为 22 个感知值，输出为 6 个动作；移动使用转向和推力。
- 两个质体接触时，能量明显更高的一方持续吸取另一方。被吸的一方弹开，能量归零则死亡。
- 每个质体最多 3 个结合。结合提供弹簧力，并允许分享能量。
- 能量超过分裂阈值时分裂，子代继承一半能量和一份变异基因组。
- 满员时新个体替换能量最低的个体。

## 运行

需要 `wasm32-unknown-unknown` 目标和 [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/)。

```bash
rustup target add wasm32-unknown-unknown
cd osmos-wasm && wasm-pack build --out-dir ../osmos-web/osmos-wasm
cd ../osmos-web && npm install && npm run dev
```

开发服务器默认运行在 `http://localhost:8000`。URL 参数支持 `seed`、`lang` 和 `warmup`。

## 构建与检查

```bash
cd osmos-web
npm run build:all   # wasm-pack + vite build
npm run check       # 类型、lint、格式
npm run quality     # 死代码、重复、复杂度
CHROME_PATH=/usr/bin/google-chrome npm run verify:ui   # 真实浏览器
```

Rust 侧的门禁与完整工具说明见 `AGENTS.md`。

## 无头运行

```bash
cargo run --release -p osmos-headless -- --ticks 7200 --report 600
```

输出每行的列为 `tick,population,births,deaths,bonds,kills,bites,mean_turn,chase,flee,mean_energy,mean_age,field_energy,particle_energy`。

## 结构

- `osmos-core`：向量、环绕数学、随机数、基因组和循环网络。
- `osmos-sim`：能量场、食物热点、质体、邻域索引、世界推进和快照。
- `osmos-wasm`：WebAssembly ABI。
- `osmos-headless`：无头运行和指标输出。
- `osmos-web`：Solid 2 界面、PixiJS 渲染和质量工具配置。

## 文档

- `docs/architecture.md`：世界、能量、网络、感知、渲染和数据流。
- `docs/verification.md`：构建、浏览器、性能和语言验证。
- `docs/release.md`：发布门禁、部署和回滚。
- `docs/i18n.md`：英语和简体中文国际化。
- `CHANGELOG.md`：版本更新记录。

## 协议

[MIT](LICENSE)
