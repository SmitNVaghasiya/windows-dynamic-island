import { useEffect, useState } from "react";
import { Button } from "../../../components/ui/button";
import { Block, Row, RowText } from "../../../components/ui/card";
import { Input } from "../../../components/ui/form";
import { providerAction } from "../../../core/bridge";
import { useT } from "../../../core/i18n";
import { type SettingDef, setSetting, useSetting } from "../../../core/settings";
import { screentimeNever, screentimeTitles } from "../settings";
import { SCREENTIME_PROVIDER } from "../types";

export function ScreenTimeSettings() {
	const t = useT();
	return (
		<>
			<AppList def={screentimeNever} />
			<AppList def={screentimeTitles} />
			<Row label={t("screentime.data.label")} desc={t("screentime.data.desc")}>
				<Button onClick={() => providerAction(SCREENTIME_PROVIDER, "openFolder")}>{t("screentime.openFolder")}</Button>
			</Row>
		</>
	);
}

/** App names separated by commas; saved when leaving the field. */
function AppList({ def }: { def: SettingDef<string> }) {
	const t = useT();
	const value = useSetting(def);
	const [draft, setDraft] = useState(value);
	useEffect(() => setDraft(value), [value]);
	const commit = () => draft !== value && setSetting(def, draft);
	return (
		<Block>
			<RowText label={t(def.label)} desc={def.description && t(def.description)} />
			<Input
				value={draft}
				aria-label={t(def.label)}
				spellCheck={false}
				onChange={(e) => setDraft(e.target.value)}
				onBlur={commit}
				onKeyDown={(e) => e.key === "Enter" && commit()}
			/>
		</Block>
	);
}
