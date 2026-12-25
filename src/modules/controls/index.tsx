/**
 * Quick Controls — volume per app, output device, microphone mute and screen
 * brightness. Backend: `src-tauri/src/providers/controls/`.
 */
import { SlidersHorizontalIcon } from "lucide-react";
import { useProvider } from "../../core/bridge";
import type { IslandModule, ModuleView } from "../../core/types";
import { ControlsPanel } from "./components/ControlsPanel";
import { CONTROLS_BLUE, CONTROLS_PROVIDER, type ControlsState } from "./types";
import { panelHeight, shownControls } from "./view";

export const controlsModule: IslandModule = {
	id: "controls",
	title: "controls.title",
	settingsIcon: <SlidersHorizontalIcon size={14} />,
	useView(): ModuleView {
		const state = useProvider<ControlsState>(CONTROLS_PROVIDER);

		return {
			active: false,
			priority: 0,
			accent: CONTROLS_BLUE,
			icon: <SlidersHorizontalIcon size={14} color={CONTROLS_BLUE} />,
			expanded: <ControlsPanel state={state} />,
			expandedSize: { width: 560, height: panelHeight(shownControls(state)) },
		};
	},
};
