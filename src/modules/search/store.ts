import { createStore } from "../../core/island";

/** Mirrors `Item` in `src-tauri/src/providers/launcher/mod.rs`. */
export interface LaunchItem {
	kind: "app" | "setting" | "tool" | "file" | "folder" | "answer";
	name: string;
	detail: string;
	target: string;
}

export const LAUNCHER_PROVIDER = "launcher";
export const LAUNCHER_BLUE = "#0A84FF";

/** The global shortcut opened the page: its field takes the keyboard. */
export const launcherFocus = createStore(false);

export function requestLauncherFocus() {
	launcherFocus.set(true);
}
