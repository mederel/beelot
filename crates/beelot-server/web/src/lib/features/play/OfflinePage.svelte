<script lang="ts">
  // An address that needs the server, reached without a connection (US-275).
  import { t } from "$lib/i18n/i18n.svelte";
  import LostPage from "./LostPage.svelte";
</script>

<LostPage title={t("You are offline")} text={t("This page needs a connection.")} />
