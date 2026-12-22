<script lang="ts">
  // An address that is no page of the app (US-268).
  import { t } from "$lib/i18n/i18n.svelte";
  import LostPage from "./LostPage.svelte";
</script>

<LostPage title={t("Page not found")} text={t("This page does not exist or has moved.")} />
