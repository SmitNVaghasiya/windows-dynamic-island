import { type ReactNode, useEffect, useRef, useState } from "react";
import { cn } from "../../../core/cn";
import { useIsland } from "../../../core/island";

/** How long what was set here wins over what Windows reports back. */
const HOLD_MS = 800;

/** One row: an icon (a mute button when `onMute` is given), a name, a slider. */
export function Slider({
	label,
	level,
	icon,
	muted,
	muteLabel,
	onMute,
	onChange,
}: {
	label: string;
	level: number;
	icon: ReactNode;
	muted?: boolean;
	muteLabel?: string;
	onMute?: () => void;
	onChange: (level: number) => void;
}) {
	const island = useIsland();
	// Shown while dragging and just after, so the thumb doesn't jump back.
	const [local, setLocal] = useState<number | null>(null);
	const timer = useRef<number | undefined>(undefined);
	// The row can go mid-drag, when its app stops playing.
	// biome-ignore lint/correctness/useExhaustiveDependencies: unmount only
	useEffect(
		() => () => {
			window.clearTimeout(timer.current);
			island.keepOpen(false, "controls");
		},
		[],
	);
	const percent = Math.round((local ?? level) * 100);

	const release = () => island.keepOpen(false, "controls");
	const iconClass = cn("grid size-5 shrink-0 place-items-center text-text-dim [&_img]:size-4", muted && "opacity-45");

	return (
		<div className="flex h-6.5 shrink-0 items-center gap-2">
			{onMute ? (
				<button
					type="button"
					className={cn(iconClass, "transition-colors hover:text-text")}
					title={muteLabel}
					aria-label={muteLabel}
					aria-pressed={!!muted}
					onClick={onMute}
				>
					{icon}
				</button>
			) : (
				<span className={iconClass}>{icon}</span>
			)}
			<span className="w-32 shrink-0 truncate text-[12px]" title={label}>
				{label}
			</span>
			<input
				type="range"
				min={0}
				max={100}
				step={1}
				value={percent}
				aria-label={label}
				aria-valuetext={`${percent}%`}
				className={cn("h-1 min-w-0 flex-1 cursor-pointer accent-white", muted && "opacity-45")}
				// The pointer may wander off the island mid-drag.
				onPointerDown={() => island.keepOpen(true, "controls")}
				onPointerUp={release}
				onPointerCancel={release}
				onChange={(e) => {
					const next = Number(e.currentTarget.value) / 100;
					setLocal(next);
					window.clearTimeout(timer.current);
					timer.current = window.setTimeout(() => setLocal(null), HOLD_MS);
					onChange(next);
				}}
			/>
			<span className="w-8 shrink-0 text-right text-[11px] text-text-dim tabular-nums">{percent}%</span>
		</div>
	);
}
