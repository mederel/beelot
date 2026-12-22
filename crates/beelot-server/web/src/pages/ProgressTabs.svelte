<script lang="ts">
  import { t } from "$lib/i18n/i18n.svelte";
  import SubTabs from "$lib/ui/SubTabs.svelte";
  let { current }: { current: "stats" | "leaderboard" } = $props();
</script>

<SubTabs label={t("Progress")} items={[{ href: "/stats", text: t("My statistics"), current: current === "stats" }, { href: "/leaderboard", text: t("Leaderboard"), current: current === "leaderboard" }]} />
