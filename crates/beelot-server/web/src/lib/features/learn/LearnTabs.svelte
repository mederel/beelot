<script lang="ts">
  // Lessons and Rules are two views of one utility (US-275).
  import { t } from "$lib/i18n/i18n.svelte";
  import SubTabs from "$lib/ui/SubTabs.svelte";
  let { current }: { current: "tutorial" | "rules" } = $props();
</script>

<SubTabs label={t("Learn")} items={[{ href: "/tutorial", text: t("Lessons"), current: current === "tutorial" }, { href: "/rules", text: t("Rules"), current: current === "rules" }]} />
