/** Mirrors `src-tauri/src/providers/controls/mod.rs`. */
export const CONTROLS_PROVIDER = "controls";
export const CONTROLS_BLUE = "#64D2FF";

/** Level is 0–1. */
export interface Volume {
	level: number;
	muted: boolean;
}

export interface Output {
	id: string;
	name: string;
	default: boolean;
}

export interface AppVolume extends Volume {
	/** The app's exe path. */
	key: string;
	name: string;
	icon: string | null;
	active: boolean;
}

export interface Screen {
	id: string;
	builtIn: boolean;
	level: number;
}

export interface ControlsState {
	volume: Volume | null;
	/** `null` without a microphone. */
	micMuted: boolean | null;
	outputs: Output[];
	canSwitch: boolean;
	apps: AppVolume[];
	screens: Screen[];
}
