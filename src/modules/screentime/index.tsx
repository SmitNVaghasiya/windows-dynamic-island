import { HourglassIcon } from "lucide-react";
/**
 * Fork: screen time. How long each app was in front, today and in the last
 * 7 days; every session is kept on this PC.
 * Backend: `src-tauri/src/providers/screentime/`.
 */
import { useProvider } from "../../core/bridge";
import type { IslandModule, ModuleView } from "../../core/types";
import { ScreenTimePanel } from "./components/ScreenTimePanel";
import { ScreenTimeSettings } from "./components/ScreenTimeSettings";
import { SCREENTIME_INDIGO, SCREENTIME_PROVIDER, type ScreenTimeState } from "./types";

export const screentimeModule: IslandModule = {
	id: "screentime",
	title: "screentime.title",
	settingsIcon: <HourglassIcon size={14} />,
	SettingsSection: ScreenTimeSettings,
	useView(): ModuleView {
		const state = useProvider<ScreenTimeState>(SCREENTIME_PROVIDER);
		return {
			active: false,
			priority: 0,
			accent: SCREENTIME_INDIGO,
			icon: <HourglassIcon size={14} color={SCREENTIME_INDIGO} />,
			expanded: <ScreenTimePanel state={state} />,
			expandedSize: { width: 560, height: 250 },
		};
	},
};
