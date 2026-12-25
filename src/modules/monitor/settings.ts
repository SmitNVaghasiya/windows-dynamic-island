import type { SettingDef } from "../../core/settings";

/** Also read by the backend (`src-tauri/src/providers/monitor/mod.rs`). */
export const systemMonitorSettings = {
	alerts: {
		key: "monitor.alerts",
		label: "monitor.alerts.label",
		description: "monitor.alerts.desc",
		default: true,
	},
	showBubble: {
		key: "monitor.showBubble",
		label: "monitor.showBubble.label",
		description: "monitor.showBubble.desc",
		default: false,
	},
	log: {
		key: "monitor.log",
		label: "monitor.log.label",
		description: "monitor.log.desc",
		default: true,
	},
} satisfies Record<string, SettingDef>;

/** Not a switch, so not in the list above; the backend has the same default. */
export const monitorLogDays: SettingDef<number> = {
	key: "monitor.logDays",
	label: "monitor.logDays.label",
	default: 90,
};
