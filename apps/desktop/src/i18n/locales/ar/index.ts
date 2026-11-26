import { about } from "./about";
import { baseline } from "./baseline";
import { common } from "./common";
import { features } from "./features";
import { pages } from "./pages";
import { rules } from "./rules";
import { settings } from "./settings";

export const ar = {
  ...common,
  ...pages,
  ...features,
  ...settings,
  ...about,
  ...baseline,
  ...rules,
} as const;

export type TranslationKey = keyof typeof ar;
