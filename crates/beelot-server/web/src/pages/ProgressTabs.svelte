<script lang="ts">
  // The three views of Progress (US-276), each with its address.
  import { t } from "$lib/i18n/i18n.svelte";
  import SubTabs from "$lib/ui/SubTabs.svelte";
  let { current }: { current: "overview" | "leaderboard" | "matches" } = $props();
</script>

<SubTabs label={t("Progress")} items={[{ href: "/stats", text: t("Overview"), current: current === "overview" }, { href: "/leaderboard", text: t("Rankings"), current: current === "leaderboard" }, { href: "/stats?panel=matches", text: t("Matches"), current: current === "matches" }]} />
