import type { ControlsState } from "./types";

export interface Shown {
	volume: boolean;
	mic: boolean;
	outputs: boolean;
	/** Sliders and app rows, which set the panel's height. */
	rows: number;
}

/** Only what this PC can do: the rest of the panel stays. */
export function shownControls(state: Partial<ControlsState> | undefined): Shown {
	const volume = !!state?.volume;
	const mic = state?.micMuted != null;
	// Nothing to pick with one device, or without the Windows call that switches.
	const outputs = !!state?.canSwitch && (state.outputs?.length ?? 0) > 1;
	const rows = (volume ? 1 : 0) + (state?.screens?.length ?? 0) + (state?.apps?.length ?? 0);
	return { volume, mic, outputs, rows };
}

const ROW = 30;
const CHIPS = 30;
const MAX_HEIGHT = 300;

export function panelHeight(shown: Shown) {
	const footer = shown.mic || shown.outputs ? CHIPS : 0;
	return Math.min(MAX_HEIGHT, 52 + Math.max(shown.rows, 1) * ROW + footer);
}
