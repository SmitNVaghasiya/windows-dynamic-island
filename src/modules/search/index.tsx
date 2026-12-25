import { RocketIcon } from "lucide-react";
/**
 * Fork: the launcher — apps, Windows settings and tools, files by name or by
 * the words inside them, typed paths and sums. A global shortcut (Alt+Space by
 * default) opens it from anywhere.
 * Backend: `src-tauri/src/providers/launcher/`.
 */
import { Block, Desc } from "../../components/ui/card";
import { useT } from "../../core/i18n";
import type { IslandModule, ModuleView } from "../../core/types";
import { LauncherPanel } from "./components/LauncherPanel";
import { LAUNCHER_BLUE } from "./store";

function LauncherSettings() {
	const t = useT();
	return (
		<Block>
			<Desc>{t("search.about")}</Desc>
		</Block>
	);
}

export const searchModule: IslandModule = {
	// Not "launcher": the island uses that id for its grid of modules.
	id: "search",
	shortcut: "launcher",
	title: "search.title",
	settingsIcon: <RocketIcon size={14} />,
	SettingsSection: LauncherSettings,
	useView(): ModuleView {
		return {
			active: false,
			priority: 0,
			accent: LAUNCHER_BLUE,
			icon: <RocketIcon size={14} color={LAUNCHER_BLUE} />,
			expanded: <LauncherPanel />,
			expandedSize: { width: 560, height: 380 },
		};
	},
};
