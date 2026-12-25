import { expect, test } from "bun:test";
import { hoursMinutes } from "./types";

test("time is shown in whole hours and minutes", () => {
	expect(hoursMinutes(59_999)).toEqual({ h: 0, m: 0 });
	expect(hoursMinutes(3_600_000 * 2 + 60_000 * 14 + 59_000)).toEqual({ h: 2, m: 14 });
});
