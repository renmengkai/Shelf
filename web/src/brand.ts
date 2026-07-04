// 品牌名单一真源 —— UI 全部出现处从这里取,禁止再写死。
// 覆盖方式:构建期环境变量 VITE_APP_NAME(web/.env 或 .env.local)。
const env = (import.meta as unknown as { env?: Record<string, string> }).env;

/** 品牌名(顶栏 / 登录卡 / 演示项目名),如 "AutoForge · Shelf"。 */
export const APP_NAME: string = env?.VITE_APP_NAME || "AutoForge · Shelf";

/** 去掉间隔点的行文变体,用于句中("由 X 分享")。 */
export const APP_NAME_PLAIN: string = APP_NAME.replace(/\s*·\s*/g, " ");

/** 品牌首字符,用作顶栏 logo 占位。 */
export const APP_INITIAL: string = APP_NAME.trim().charAt(0) || "A";
