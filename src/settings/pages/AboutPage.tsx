import { useEffect, useState } from "react";
import { AppLogo, GitHubIcon } from "../../components/icons";
import { Button } from "../../components/ui/button";
import { Card, Row } from "../../components/ui/card";
import { Select } from "../../components/ui/form";
import { command, isTauri } from "../../core/bridge";
import { useT } from "../../core/i18n";
import { type SettingDef, setSetting, useSetting } from "../../core/settings";

const REPO_URL = "https://github.com/SmitNVaghasiya/windows-dynamic-island";
/** Fork: the credit NOTICE asks for; keep its wording and link. */
const AUTHOR_URL = "https://github.com/HeyyCzer";
/** Fork: projects some of the code is adapted from (both MIT). */
const CREDITS = [
	{ name: "PixelPerch by Rover1218", url: "https://github.com/Rover1218/PixelPerch", desc: "pixelperch" },
	{ name: "RustyFiles by gelenmedya", url: "https://github.com/gelenmedya/rustyfiles", desc: "rustyfiles" },
] as const;

type UpdateStatus =
	| { state: "idle" | "checking" | "latest" | "dev" | "portable" | "store" | "error" }
	| { state: "ready"; version: string };

export type UpdateMode = "auto" | "download" | "notify" | "off";

/** What the app does when it finds an update by itself (read by `src-tauri/src/updater.rs`). */
export const updateMode: SettingDef<UpdateMode> = {
	key: "updates.mode",
	label: "settings.about.mode.label",
	description: "settings.about.mode.desc",
	default: "auto",
};

/** Install by itself, download and ask, only tell, or never look. */
function ModeRow() {
	const t = useT();
	const mode = useSetting(updateMode);
	return (
		<Row as="label" label={t(updateMode.label)} desc={t(`settings.about.mode.${mode}Desc`)}>
			<Select<UpdateMode>
				value={mode}
				onChange={(v) => setSetting(updateMode, v)}
				options={[
					{ value: "auto", label: t("settings.about.mode.auto") },
					{ value: "download", label: t("settings.about.mode.download") },
					{ value: "notify", label: t("settings.about.mode.notify") },
					{ value: "off", label: t("settings.about.mode.off") },
				]}
			/>
		</Row>
	);
}

/**
 * Manual update check; a found update is downloaded and installed on demand.
 * One a background check already found shows right away.
 */
function UpdateRow() {
	const t = useT();
	const [status, setStatus] = useState<UpdateStatus>({ state: "idle" });

	useEffect(() => {
		if (!isTauri) return;
		command<string | null>("pending_update").then(
			(version) => version && setStatus((s) => (s.state === "idle" ? { state: "ready", version } : s)),
			() => {},
		);
	}, []);

	const check = async () => {
		setStatus({ state: "checking" });
		try {
			const version = await command<string | null>("check_update");
			setStatus(version ? { state: "ready", version } : { state: "latest" });
		} catch (e) {
			const known = e === "dev" || e === "portable" || e === "store";
			setStatus({ state: known ? (e as "dev" | "portable" | "store") : "error" });
		}
	};

	const desc =
		status.state === "ready"
			? t("settings.about.updates.ready", { version: status.version })
			: t(`settings.about.updates.${status.state}`);

	return (
		<Row label={t("settings.about.updates.label")} desc={desc}>
			{status.state === "ready" ? (
				<Button variant="primary" onClick={() => command("install_update")}>
					{t("settings.about.updates.install")}
				</Button>
			) : (
				<Button onClick={check} disabled={status.state === "checking"}>
					{t("settings.about.updates.check")}
				</Button>
			)}
		</Row>
	);
}

export function AboutPage() {
	const t = useT();
	const openRepo = () => (isTauri ? command("open_repo") : window.open(REPO_URL, "_blank"));
	const openLink = (url: string) => (isTauri ? command("open_external", { url }) : window.open(url, "_blank"));
	const openWhatsNew = () => (isTauri ? command("open_whats_new") : window.open("#whats-new", "_blank"));

	return (
		<>
			<div className="flex flex-col items-center gap-2.5 pt-4.5 pb-2.5 [&_svg]:drop-shadow-[0_8px_24px_rgba(143,148,255,0.18)]">
				<AppLogo size={72} />
				<div className="mt-1 text-[22px] font-bold tracking-[-0.015em]">Island for Windows</div>
				<span className="rounded-full bg-white/6 px-2.5 py-0.75 text-[12px] font-semibold text-text-dim tabular-nums">
					{t("settings.about.version", { version: __APP_VERSION__ })}
				</span>
			</div>
			<Card>
				<Row label={t("settings.about.source")} desc={REPO_URL.replace("https://", "")}>
					<Button onClick={openRepo}>
						<GitHubIcon size={14} />
						GitHub
					</Button>
				</Row>
				<Row label="Original by HeyyCzer" desc={AUTHOR_URL.replace("https://", "")}>
					<Button onClick={() => openLink(AUTHOR_URL)}>
						<GitHubIcon size={14} />
						GitHub
					</Button>
				</Row>
				{CREDITS.map((credit) => (
					<Row key={credit.url} label={credit.name} desc={t(`settings.about.credits.${credit.desc}`)}>
						<Button onClick={() => openLink(credit.url)}>
							<GitHubIcon size={14} />
							GitHub
						</Button>
					</Row>
				))}
				<UpdateRow />
				<ModeRow />
				<Row label={t("whatsNew.about.label")} desc={t("whatsNew.about.desc")}>
					<Button onClick={openWhatsNew}>{t("whatsNew.about.open")}</Button>
				</Row>
				<Row label={t("settings.about.license")} desc="GNU GPL v3.0"></Row>
			</Card>
		</>
	);
}
