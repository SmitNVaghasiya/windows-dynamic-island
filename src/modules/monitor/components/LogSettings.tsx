import { Button } from "../../../components/ui/button";
import { Row } from "../../../components/ui/card";
import { Select } from "../../../components/ui/form";
import { providerAction } from "../../../core/bridge";
import { useT } from "../../../core/i18n";
import { setSetting, useSetting } from "../../../core/settings";
import { monitorLogDays } from "../settings";
import { MONITOR_PROVIDER } from "../types";

/** 0: keep all. */
const DAYS = [30, 90, 180, 365, 0];

/** How long the saved readings are kept, and where they are. */
export function LogSettings() {
	const t = useT();
	const days = useSetting(monitorLogDays);
	return (
		<Row label={t("monitor.logDays.label")} desc={t("monitor.logDays.desc")}>
			<div className="flex gap-2">
				<Select<number>
					value={days}
					aria-label={t("monitor.logDays.label")}
					onChange={(v) => setSetting(monitorLogDays, v)}
					options={DAYS.map((n) => ({
						value: n,
						label: n ? t("monitor.logDays.days", { n }) : t("monitor.logDays.all"),
					}))}
				/>
				<Button onClick={() => providerAction(MONITOR_PROVIDER, "openLog")}>{t("monitor.logDays.open")}</Button>
			</div>
		</Row>
	);
}
