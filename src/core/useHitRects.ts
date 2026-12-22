import { useEffect } from "react";
import { command, isTauri } from "./bridge";

const PAD = 6;
/** Fork: measurements in a row with nothing moving before the island counts as at rest. */
const IDLE_AFTER = 10;
/** Fork: at rest it's measured this often (ms), not every few frames. */
const IDLE_EVERY = 100;

/**
 * Keeps the backend informed about which parts of the transparent window are
 * interactive. Every element marked with `data-hit` counts; the rects follow
 * animations because they are re-measured every few frames, and now and then at rest.
 */
export function useHitRects() {
	useEffect(() => {
		if (!isTauri) return;
		let frame = 0;
		let raf = 0;
		let timer = 0;
		let still = 0;
		let last = "";

		const tick = () => {
			if (still > IDLE_AFTER || frame++ % 3 === 0) measure();
			if (still > IDLE_AFTER) timer = window.setTimeout(tick, IDLE_EVERY);
			else raf = requestAnimationFrame(tick);
		};
		const measure = () => {
			const rects = Array.from(document.querySelectorAll<HTMLElement>("[data-hit]")).map((el) => {
				const r = el.getBoundingClientRect();
				return {
					x: Math.round(r.left - PAD),
					y: Math.round(Math.max(0, r.top - PAD)),
					width: Math.round(r.width + PAD * 2),
					height: Math.round(r.height + PAD * 2),
				};
			});
			const key = JSON.stringify(rects);
			still++;
			if (key !== last) {
				last = key;
				still = 0;
				command("set_hit_rects", { rects });
			}
		};
		raf = requestAnimationFrame(tick);
		return () => {
			cancelAnimationFrame(raf);
			window.clearTimeout(timer);
		};
	}, []);
}
