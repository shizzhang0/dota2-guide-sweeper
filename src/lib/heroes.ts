import { lang } from './i18n.svelte'

/**
 * 英雄英文名 → 国服官方中文名。
 * 数据取自 Dota 2 客户端自带的本地化文件（pak01_dir.vpk 里的
 * resource/localization/abilities_english.txt 和 abilities_schinese.txt，2026-12-12，共 128 个英雄）。
 * 英雄名的键形如 "npc_dota_hero_bex:n"；带 _carnival 的是活动模式里的单位，不是英雄。
 * 出新英雄后照同样的办法补上；没收录的英雄照样显示英文名。
 *
 * 键是去掉空格、标点并转小写后的英文名，因为创意工坊标签的写法不统一
 * （见过 "TINKER"、"Ring Master"）。
 */
const HERO_NAMES: Record<string, string> = {
  abaddon: '亚巴顿', // Abaddon
  alchemist: '炼金术士', // Alchemist
  ancientapparition: '远古冰魄', // Ancient Apparition
  antimage: '敌法师', // Anti-Mage
  arcwarden: '天穹守望者', // Arc Warden
  axe: '斧王', // Axe
  bane: '祸乱之源', // Bane
  batrider: '蝙蝠骑士', // Batrider
  beastmaster: '兽王', // Beastmaster
  bexbogg: '贝格至友', // Bex & Bogg
  bloodseeker: '血魔', // Bloodseeker
  bountyhunter: '赏金猎人', // Bounty Hunter
  brewmaster: '酒仙', // Brewmaster
  bristleback: '钢背兽', // Bristleback
  broodmother: '育母蜘蛛', // Broodmother
  centaurwarrunner: '半人马战行者', // Centaur Warrunner
  chaosknight: '混沌骑士', // Chaos Knight
  chen: '陈', // Chen
  clinkz: '克林克兹', // Clinkz
  clockwerk: '发条技师', // Clockwerk
  crystalmaiden: '水晶室女', // Crystal Maiden
  darkseer: '黑暗贤者', // Dark Seer
  darkwillow: '邪影芳灵', // Dark Willow
  dawnbreaker: '破晓辰星', // Dawnbreaker
  dazzle: '戴泽', // Dazzle
  deathprophet: '死亡先知', // Death Prophet
  disruptor: '干扰者', // Disruptor
  doom: '末日使者', // Doom
  dragonknight: '龙骑士', // Dragon Knight
  drowranger: '卓尔游侠', // Drow Ranger
  earthspirit: '大地之灵', // Earth Spirit
  earthshaker: '撼地者', // Earthshaker
  eldertitan: '上古巨神', // Elder Titan
  emberspirit: '灰烬之灵', // Ember Spirit
  enchantress: '魅惑魔女', // Enchantress
  enigma: '谜团', // Enigma
  facelessvoid: '虚空假面', // Faceless Void
  grimstroke: '天涯墨客', // Grimstroke
  gyrocopter: '矮人直升机', // Gyrocopter
  hoodwink: '森海飞霞', // Hoodwink
  huskar: '哈斯卡', // Huskar
  invoker: '祈求者', // Invoker
  io: '艾欧', // Io
  jakiro: '杰奇洛', // Jakiro
  juggernaut: '主宰', // Juggernaut
  keeperofthelight: '光之守卫', // Keeper of the Light
  kez: '凯', // Kez
  kunkka: '昆卡', // Kunkka
  largo: '朗戈', // Largo
  legioncommander: '军团指挥官', // Legion Commander
  leshrac: '拉席克', // Leshrac
  lich: '巫妖', // Lich
  lifestealer: '噬魂鬼', // Lifestealer
  lina: '莉娜', // Lina
  lion: '莱恩', // Lion
  lonedruid: '独行德鲁伊', // Lone Druid
  luna: '露娜', // Luna
  lycan: '狼人', // Lycan
  magnus: '马格纳斯', // Magnus
  marci: '玛西', // Marci
  mars: '玛尔斯', // Mars
  medusa: '美杜莎', // Medusa
  meepo: '米波', // Meepo
  mirana: '米拉娜', // Mirana
  monkeyking: '齐天大圣', // Monkey King
  morphling: '变体精灵', // Morphling
  muerta: '琼英碧灵', // Muerta
  nagasiren: '娜迦海妖', // Naga Siren
  naturesprophet: '自然先知', // Nature's Prophet
  necrophos: '瘟疫法师', // Necrophos
  nightstalker: '暗夜魔王', // Night Stalker
  nyxassassin: '司夜刺客', // Nyx Assassin
  ogremagi: '食人魔魔法师', // Ogre Magi
  omniknight: '全能骑士', // Omniknight
  oracle: '神谕者', // Oracle
  outworlddestroyer: '殁境神蚀者', // Outworld Destroyer
  pangolier: '石鳞剑士', // Pangolier
  phantomassassin: '幻影刺客', // Phantom Assassin
  phantomlancer: '幻影长矛手', // Phantom Lancer
  phoenix: '凤凰', // Phoenix
  primalbeast: '獸', // Primal Beast
  puck: '帕克', // Puck
  pudge: '帕吉', // Pudge
  pugna: '帕格纳', // Pugna
  queenofpain: '痛苦女王', // Queen of Pain
  razor: '雷泽', // Razor
  riki: '力丸', // Riki
  ringmaster: '百戏大王', // Ringmaster
  rubick: '拉比克', // Rubick
  sandking: '沙王', // Sand King
  shadowdemon: '暗影恶魔', // Shadow Demon
  shadowfiend: '影魔', // Shadow Fiend
  shadowshaman: '暗影萨满', // Shadow Shaman
  silencer: '沉默术士', // Silencer
  skywrathmage: '天怒法师', // Skywrath Mage
  slardar: '斯拉达', // Slardar
  slark: '斯拉克', // Slark
  snapfire: '电炎绝手', // Snapfire
  sniper: '狙击手', // Sniper
  spectre: '幽鬼', // Spectre
  spiritbreaker: '裂魂人', // Spirit Breaker
  stormspirit: '风暴之灵', // Storm Spirit
  sven: '斯温', // Sven
  techies: '工程师', // Techies
  templarassassin: '圣堂刺客', // Templar Assassin
  terrorblade: '恐怖利刃', // Terrorblade
  tidehunter: '潮汐猎人', // Tidehunter
  timbersaw: '伐木机', // Timbersaw
  tinker: '修补匠', // Tinker
  tiny: '小小', // Tiny
  treantprotector: '树精卫士', // Treant Protector
  trollwarlord: '巨魔战将', // Troll Warlord
  tusk: '巨牙海民', // Tusk
  underlord: '孽主', // Underlord
  undying: '不朽尸王', // Undying
  ursa: '熊战士', // Ursa
  vengefulspirit: '复仇之魂', // Vengeful Spirit
  venomancer: '剧毒术士', // Venomancer
  viper: '冥界亚龙', // Viper
  visage: '维萨吉', // Visage
  voidspirit: '虚无之灵', // Void Spirit
  warlock: '术士', // Warlock
  weaver: '编织者', // Weaver
  windranger: '风行者', // Windranger
  winterwyvern: '寒冬飞龙', // Winter Wyvern
  witchdoctor: '巫医', // Witch Doctor
  wraithking: '冥魂大帝', // Wraith King
  zeus: '宙斯', // Zeus
  // 标签里的旧名或别的写法
  outworlddevourer: '殁境神蚀者', // Outworld Devourer（Outworld Destroyer 的旧名）
  bexandbogg: '贝格至友', // Bex and Bogg（新英雄，还没见过标签，以防 & 写成 and）
}

const key = (en: string) => en.toLowerCase().replace(/[^a-z]/g, '')

/** 英雄的中文名；认不出的返回英文原名 */
export function heroName(en: string): string {
  return HERO_NAMES[key(en)] ?? en
}

/** 表格里显示的英雄名：中文界面用中文名，英文界面用标签里的英文名 */
export function heroLabel(en: string): string {
  return lang() === 'en' ? en : heroName(en)
}
