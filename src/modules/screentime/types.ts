export interface AppTime {
	name: string;
	exe: string;
	icon: string | null;
	ms: number;
}

/** Mirrors `ScreenTimeState` in `src-tauri/src/providers/screentime/mod.rs`. */
export interface ScreenTimeState {
	/** Longest first. */
	today: AppTime[];
	week: AppTime[];
	/** The last 7 days, oldest first. */
	days: { date: string; ms: number }[];
}

export const SCREENTIME_PROVIDER = "screentime";
export const SCREENTIME_INDIGO = "#5E5CE6";

/** Whole hours and minutes, rounded down. */
export function hoursMinutes(ms: number) {
	const minutes = Math.floor(ms / 60_000);
	return { h: Math.floor(minutes / 60), m: minutes % 60 };
}
