import { AppWindowIcon, MicIcon, MicOffIcon, SunIcon, Volume2Icon, VolumeXIcon } from "lucide-react";
import { type ReactNode, useEffect } from "react";
import { providerAction } from "../../../core/bridge";
import { cn } from "../../../core/cn";
import { useT } from "../../../core/i18n";
import { CONTROLS_PROVIDER, type ControlsState } from "../types";
import { shownControls } from "../view";
import { Slider } from "./Slider";

const act = (action: string, payload: unknown) => void providerAction(CONTROLS_PROVIDER, action, payload);

export function ControlsPanel({ state }: { state: ControlsState | undefined }) {
	const t = useT();

	// Windows is only read while the panel is open.
	useEffect(() => {
		act("watch", true);
		return () => act("watch", false);
	}, []);

	const shown = shownControls(state);
	const screens = state?.screens ?? [];
	const external = screens.filter((s) => !s.builtIn);

	return (
		<div className="flex h-full flex-col gap-2">
			<div className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto [scrollbar-width:none]" data-scroll>
				{state?.volume && (
					<Slider
						label={t("controls.volume")}
						level={state.volume.level}
						muted={state.volume.muted}
						muteLabel={t(state.volume.muted ? "controls.unmute" : "controls.mute", { name: t("controls.volume") })}
						icon={state.volume.muted ? <VolumeXIcon size={14} /> : <Volume2Icon size={14} />}
						onMute={() => act("volume", { muted: !state.volume?.muted })}
						onChange={(level) => act("volume", { level })}
					/>
				)}
				{screens.map((screen) => (
					<Slider
						key={screen.id}
						label={
							screen.builtIn ? t("controls.laptopScreen") : t("controls.screen", { n: external.indexOf(screen) + 1 })
						}
						level={screen.level}
						icon={<SunIcon size={14} />}
						onChange={(level) => act("brightness", { id: screen.id, level })}
					/>
				))}
				{state?.apps.map((app) => (
					<Slider
						key={app.key}
						label={app.name}
						level={app.level}
						muted={app.muted}
						muteLabel={t(app.muted ? "controls.unmute" : "controls.mute", { name: app.name })}
						icon={app.icon ? <img src={app.icon} alt="" draggable={false} /> : <AppWindowIcon size={14} />}
						onMute={() => act("app", { key: app.key, muted: !app.muted })}
						onChange={(level) => act("app", { key: app.key, level })}
					/>
				))}
			</div>

			{(shown.mic || shown.outputs) && (
				<div className="flex shrink-0 items-center gap-1.5">
					{shown.mic && (
						<Pill
							pressed={!!state?.micMuted}
							className={cn(state?.micMuted && "bg-[rgba(255,69,58,0.22)] text-[#FF453A]")}
							onClick={() => act("mic", { muted: !state?.micMuted })}
						>
							{state?.micMuted ? <MicOffIcon size={12} /> : <MicIcon size={12} />}
							{t(state?.micMuted ? "controls.micOff" : "controls.micOn")}
						</Pill>
					)}
					{shown.outputs && (
						<fieldset
							className="ml-auto flex min-w-0 gap-1.5 overflow-x-auto [scrollbar-width:none]"
							aria-label={t("controls.output")}
						>
							{state?.outputs.map((o) => (
								<Pill
									key={o.id}
									pressed={o.default}
									className={cn(o.default && "bg-white/20 text-text")}
									onClick={() => act("output", { id: o.id })}
								>
									<span className="max-w-40 truncate" title={o.name}>
										{o.name}
									</span>
								</Pill>
							))}
						</fieldset>
					)}
				</div>
			)}
		</div>
	);
}

function Pill({
	pressed,
	className,
	onClick,
	children,
}: {
	pressed: boolean;
	className?: string;
	onClick: () => void;
	children: ReactNode;
}) {
	return (
		<button
			type="button"
			aria-pressed={pressed}
			className={cn(
				"flex h-6.5 shrink-0 items-center gap-1.25 rounded-full bg-white/6 px-2.5 text-[11.5px] font-semibold text-text-dim transition-colors hover:text-text",
				className,
			)}
			onClick={onClick}
		>
			{children}
		</button>
	);
}
