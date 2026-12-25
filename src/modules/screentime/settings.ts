import type { SettingDef } from "../../core/settings";

/**
 * Apps, separated by commas, matched against an app's name and exe.
 * Both also read, with the same defaults, in `src-tauri/src/providers/screentime/mod.rs`.
 */
export const screentimeNever: SettingDef<string> = {
	key: "screentime.never",
	label: "screentime.never.label",
	description: "screentime.never.desc",
	default: "WhatsApp, Instagram",
};

export const screentimeTitles: SettingDef<string> = {
	key: "screentime.titles",
	label: "screentime.titles.label",
	description: "screentime.titles.desc",
	default: "Visual Studio Code, Windows Terminal",
};
