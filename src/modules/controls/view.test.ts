import { expect, test } from "bun:test";
import { panelHeight, shownControls } from "./view";

const speakers = { id: "a", name: "Speakers", default: true };
const headset = { id: "b", name: "Headset", default: false };

test("nothing known yet shows no controls", () => {
	expect(shownControls(undefined)).toEqual({ volume: false, mic: false, outputs: false, rows: 0 });
});

test("the output picker needs two devices and a way to switch", () => {
	expect(shownControls({ outputs: [speakers], canSwitch: true }).outputs).toBe(false);
	expect(shownControls({ outputs: [speakers, headset], canSwitch: false }).outputs).toBe(false);
	expect(shownControls({ outputs: [speakers, headset], canSwitch: true }).outputs).toBe(true);
});

test("an unmuted microphone is still shown, and no screen means no slider", () => {
	const shown = shownControls({ micMuted: false, volume: { level: 0, muted: true }, screens: [] });
	expect(shown).toEqual({ volume: true, mic: true, outputs: false, rows: 1 });
});

test("the panel grows with its rows up to a limit", () => {
	const rows = (n: number) => panelHeight({ volume: true, mic: false, outputs: false, rows: n });
	expect(rows(3)).toBeGreaterThan(rows(1));
	expect(rows(40)).toBe(rows(60));
});
