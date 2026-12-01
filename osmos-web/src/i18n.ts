export type Locale = "en" | "zh";

const en = {
  documentTitle: "Osmos: neural ecology",
  brand: "OSMOS",
  tagline: "neural ecology",
  seed: "SEED",
  population: "POPULATION",
  births: "BIRTHS",
  deaths: "DEATHS",
  tick: "TICK",
  fieldEnergy: "FIELD",
  meanEnergy: "MEAN ENERGY",
  meanAge: "MEAN AGE",
  bonds: "BONDS",
  kills: "KILLS",
  pause: "Pause",
  resume: "Resume",
  reset: "Reset",
  speedGroup: "Simulation speed",
  languageChinese: "中文",
  languageEnglish: "EN",
  switchToChinese: "Switch to Chinese",
  switchToEnglish: "Switch to English",
  inspector: "Cell",
  close: "Close",
  cellEnergy: "ENERGY",
  cellAge: "AGE",
  cellHue: "HUE",
  cellMetabolism: "METABOLISM",
  cellMutation: "MUTATION",
  cellSplit: "SPLIT",
  cellThrust: "THRUST",
  cellIntake: "INTAKE",
  cellBonds: "BONDS",
  hint: "Click a cell to inspect it",
  loading: "Starting ecology",
  caption:
    "Each cell runs a random recurrent network. Energy, mutation and death decide what survives. No training signal.",
  help: "How it works",
  helpTitle: "How Osmos works",
  helpIntro:
    "Cells search for drifting food, bond with neighbours and drain each other. Nothing is trained; survivors pass on a mutated network.",
  helpLegend: "What to look for",
  legendFood: "Teal patches are food. They drift.",
  legendFeed: "Gold lines show energy moving from prey to predator.",
  legendBond: "Thin teal lines are bonds. Bonded cells share energy.",
  legendKill: "A ring marks a cell that just died.",
  legendCell: "Size follows energy. The larger cell wins a contact.",
  helpControls: "Controls",
  helpSpace: "Space pauses or resumes.",
  helpClick: "Click a cell to inspect it.",
  helpReset: "Reset starts a new world with a new seed.",
  errorTitle: "Simulation failed to load",
  errorMessage: "The simulation engine failed to load.",
  retry: "Retry",
  canvasLabel:
    "Thousands of colored cells swim in an energy field. Each cell is controlled by its own recurrent neural network.",
} as const;

export type MessageKey = keyof typeof en;

const zh: Record<MessageKey, string> = {
  documentTitle: "Osmos：神经生态",
  brand: "OSMOS",
  tagline: "神经生态",
  seed: "种子",
  population: "数量",
  births: "出生",
  deaths: "死亡",
  tick: "步数",
  fieldEnergy: "场能量",
  meanEnergy: "平均能量",
  meanAge: "平均年龄",
  bonds: "结合",
  kills: "捕食",
  pause: "暂停",
  resume: "继续",
  reset: "重置",
  speedGroup: "模拟速度",
  languageChinese: "中文",
  languageEnglish: "EN",
  switchToChinese: "切换到中文",
  switchToEnglish: "切换到英文",
  inspector: "质体",
  close: "关闭",
  cellEnergy: "能量",
  cellAge: "年龄",
  cellHue: "色相",
  cellMetabolism: "代谢",
  cellMutation: "变异率",
  cellSplit: "分裂阈值",
  cellThrust: "推力",
  cellIntake: "摄取",
  cellBonds: "结合",
  hint: "点击质体查看详情",
  loading: "正在启动生态",
  caption: "每个质体运行一个随机循环网络。能量、变异和死亡决定谁留下。没有训练信号。",
  help: "说明",
  helpTitle: "Osmos 是什么",
  helpIntro:
    "质体在漂移的食物间觅食、结合，并互相吸取能量。没有训练，活下来的个体把变异后的网络传给下一代。",
  helpLegend: "画面怎么看",
  legendFood: "青色斑块是食物，会漂移。",
  legendFeed: "金色连线表示能量从猎物流向捕食者。",
  legendBond: "细青线是结合，结合的质体分享能量。",
  legendKill: "圆环表示刚有质体死亡。",
  legendCell: "体型随能量增长，接触时更大的一方占优。",
  helpControls: "操作",
  helpSpace: "空格暂停或继续。",
  helpClick: "点击质体查看详情。",
  helpReset: "重置会用新种子开始。",
  errorTitle: "模拟加载失败",
  errorMessage: "模拟引擎未能加载。",
  retry: "重试",
  canvasLabel: "上千个彩色质体在能量场中游动。每个质体由自己的循环神经网络控制。",
};

export const messages: Record<Locale, Record<MessageKey, string>> = { en, zh };

const localeFrom = (value: string | null | undefined): Locale | null => {
  const tag = value?.toLowerCase();
  if (tag?.startsWith("zh")) return "zh";
  if (tag?.startsWith("en")) return "en";
  return null;
};

const queryLocale = (): Locale | null =>
  localeFrom(new URLSearchParams(window.location.search).get("lang"));

const storedLocale = (): Locale | null => {
  try {
    const stored = window.localStorage.getItem("osmos.locale");
    return stored === "zh" || stored === "en" ? stored : null;
  } catch {
    // 隐私模式或沙箱环境可能禁用存储。
    return null;
  }
};

const browserLocale = (): Locale => localeFrom(window.navigator.language) ?? "en";

export function readLocale(): Locale {
  return queryLocale() ?? storedLocale() ?? browserLocale();
}

export function persistLocale(locale: Locale) {
  try {
    window.localStorage.setItem("osmos.locale", locale);
  } catch {
    // 存储不可用时保留内存中的语言设置。
  }
}

export function localeTag(locale: Locale) {
  return locale === "zh" ? "zh-Hans" : "en";
}
