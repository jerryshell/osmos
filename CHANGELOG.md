# 更新记录

## 未发布

- 使用 `@ui-sdk/solid` 的 Dialog 实现帮助面板，说明画面图例和操作。
- 帮助面板按需加载，入口 JavaScript 从 65.72 KB 降到 30.80 KB。
- 帮助面板支持 Esc 关闭和 `?` 快捷键，按钮不小于 44 px。
- 控件加入 safe-area 内边距和固定 z-index 变量。
- 新增 `@ui-sdk/solid` 和 `@ui-sdk/core`。

## v3.2.0

- 食物改为 10 个漂移热点，取消全场均匀光照，静止会饿死。
- 移动改为转向加推力，最大转向 0.07 弧度每步；加入两个可进化的转向响应基因。
- 感知扩到 22 个输入，新增最近邻的接近度、方位和能量差。
- 接触即事件：碰撞推开，能量比超过 1.2 时持续吸取，猎物被咬时弹开，吸干则死亡。
- 满员时新个体替换能量最低者，能量直接决定繁殖机会。
- 渲染增加吸取金线、捕食高亮环；HUD 增加捕食数。
- 无头输出增加捕食、吸取、追击率和逃离率。
- wasm 从 64.02 KB 增到 74.72 KB。

## v3.1.0

- 质体增加结合、分享和攻击。结合产生弹簧力，最多 3 个伙伴；分享转移能量；攻击偷取能量。
- 网络从 `16-12-3` 扩到 `18-12-6`，基因组从 363 增到 450 个权重。
- 感知增加结合数量和伙伴能量差；新增 32 × 32 邻域索引。
- 快照增加结合双下标，界面绘制结合线并显示结合数。
- 无头输出增加结合列。
- 测试增加到 19 个，新增结合对称性检查。

## 未发布

- 浏览器验证从 Playwright 换成 `agent-browser`，使用系统 Chrome。
- 删除 `playwright` 依赖和 CI 的浏览器下载步骤。
- 加入 Fallow：死代码、重复代码、复杂度和健康分，配置在 `.fallowrc.json`。
- 加入 Oxfmt 格式化，配置在 `.oxfmtrc.json`，`npm run check` 包含格式检查。
- 收紧 Oxlint：correctness 报错，开启 suspicious、perf、import、jsx-a11y 和 unicorn。
- 新增 `AGENTS.md`，记录质量门禁、工具用法和约定。
- 修复 HUD 统计按 `requestAnimationFrame` 返回值取模的问题，改为按帧计数。
- 拆分 `createEcology`、帧循环和验证脚本的静态服务器，Fallow 报告归零。
- Vite 增加 `server.warmup` 和 `optimizeDeps.include`，缩短开发冷启动。

## v3.0.1

- 升级 Solid 到 2.0.4，渲染入口换成 `@solidjs/web`，构建插件换成 `@solidjs/vite-plugin` 3.0.1。
- 按 Solid 2 迁移：`onMount` 改为 `onSettled` 并返回清理函数，`createEffect` 拆成计算和副作用两段，移除 `batch`。
- TypeScript 从 5.9 升到 7.0.2，Vite 升到 8.4.0，Oxlint 升到 1.96.0，Playwright 升到 1.65.1。
- Rust 依赖：`wasm-bindgen` 0.2.130，`js-sys` 0.3.107。
- 移除 release profile 的 `strip = true`，恢复 wasm-bindgen 需要的 target features 段。
- Vercel 构建固定 `wasm-pack` 0.15.1。
- CI 升级到 `actions/checkout@v7` 和 `actions/setup-node@v7`。
- 入口 JavaScript 从 39.47 KB 增到 62.85 KB，wasm 从 54.11 KB 降到 54.06 KB。

## v3.0.0

- 重写为神经生态模拟：能量场、质体、随机循环网络、繁殖、变异和死亡。
- 删除质量、颗粒、喷出物、场力井、场景、冠军基因组和遗传算法回合。
- 每个质体运行一个 `16-12-3` 循环网络，基因组还包含色相、体型、代谢、变异率、分裂阈值和推力。
- 能量场为 160 × 160 网格。光照、五点扩散和按比例摄取形成稳定能量平衡。
- 能量、耗散和场总量守恒，测试覆盖守恒、数量上限、确定性和分裂。
- 渲染换成 PixiJS 和 WebGL：能量场纹理、发光质体、选中描边。
- 界面换成数量、出生、死亡、步数、平均能量和种子，保留暂停、速度、重置和中英切换。
- 界面拆成 `Hud`、`Inspector`、`Controls`、`ErrorCard` 组件，引擎和帧循环收进 `createEcology` 自定义 primitive。
- 支持 URL 参数 `seed`、`lang` 和 `warmup`。
- wasm 从 102.09 KB 降到 54.11 KB。
- Rust 测试 17 个通过。TypeScript 和 Oxlint 通过。
- 站点部署从 1Panel 静态托管切换到 Vercel。
- 新增 `vercel.json`、`scripts/vercel-build.sh` 和 `.vercelignore`。
- Vercel 构建在缺少工具链时安装 Rust、`wasm32-unknown-unknown` 目标和 `wasm-pack`。
- 不绑定自定义域名，生产地址为 `osmos-wine.vercel.app`。
- `jerryshell.eu.org` 的记录不变，旧 1Panel 站点保留，作为回滚路径。

## v2.0.1

- 删除脚本猎手、脚本猎物和单学习者训练路径。64 个质体全部是学习者。
- 删除 `Trainer`、`--train`、`--holdout`、`--probe`。
- 删除质体角色字段以及浏览器中的角色标签和描边。
- 删除 `osmos-wasm/cargo_watch.bat`、`wasm_pack_build.bat`、`wasm_pack_build.sh`。
- wasm 从 111.16 KB 降到 102.09 KB，gzip 从 46.29 KB 降到 42.96 KB。
- 站点纳入 1Panel 管理，类型 `static`。
- 生产站点全量静态部署，`/next/` 同步为同一构建。

## v2.0.0

- 正式发布零玩家质量生态。
- 颗粒储备 120 质量，维持 236 个颗粒。
- 加载训练冠军基因组。
- 英语和简体中文界面。
- 生产站点已切换。

## v2.0.0-rc.2

- 增加颗粒储备。初始储备为 120 质量，颗粒少于 236 个时补充。
- 总质量包含颗粒储备，补充过程不破坏质量守恒。
- 输出颗粒摄入计数。
- 三个种子的 60 代训练平均质量提高到 8.5 到 9.9，存活 21 到 23。
- 重新导出冠军基因组。

## v2.0.0-rc.1

- 零玩家质量生态。64 个质体全部由控制网络驱动。
- 质量较大者按重叠比例渐进吸收，质量相同时弹开。
- 地图边界环绕。移动、碰撞、场力和感知使用最短环绕距离。
- 浏览器启动时加载训练冠军基因组。8 个精确副本和 56 个变异副本进入第一代。
- 增加中心场力场景和可配置重力指数。
- 增加英语和简体中文界面。
- 增加质体检查面板、暂停、调速和场景切换。
- 增加 10 分钟浸泡、单场景过滤、跨浏览器冒烟和交互验证。

已知限制。

- 浏览器中的学习仍从冠军起点继续演化，不保证每一代都有明显智能行为。
- WebKit 无头测试在手机 1× 为 44.6 fps，低于 Chromium 和 Firefox。
- 尚未验证 Safari 真机、真实移动网络和生产回滚。
