<script lang="ts">
  // An on/off setting: a button with role="switch", its label and an optional line under it.
  import { sfx } from "$lib/audio/sfx";
  let { checked = $bindable(), label, hint = "", onchange, id }: { checked: boolean; label: string; hint?: string; onchange?: (on: boolean) => void; id?: string } = $props();
  function toggle() {
    checked = !checked;
    sfx.play("toggle");
    onchange?.(checked);
  }
</script>

<div class="row">
  <span class="text">
    <strong>{label}</strong>
    {#if hint}<small>{hint}</small>{/if}
  </span>
  <button {id} type="button" role="switch" aria-checked={checked} aria-label={label} class={["switch", { on: (checked) }]}  onclick={toggle}><span class="knob"></span></button>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.9rem 0;
  }
  .text {
    display: grid;
    gap: 0.15rem;
  }
  strong {
    font-weight: 600;
  }
  small {
    color: var(--color-muted);
    font-size: 0.85rem;
  }
  .switch {
    position: relative;
    flex: none;
    width: 3.25rem;
    height: 2.75rem;
    cursor: pointer;
  }
  /* The track is 2 rem tall; the button around it is 2.75 rem, the height of a touch target (US-201). */
  .switch::before {
    content: "";
    position: absolute;
    inset: 0.375rem 0;
    border-radius: 99px;
    background: rgb(var(--tint) / 0.14);
    box-shadow: inset 0 1px 3px rgb(0 0 0 / 0.4);
    transition: background 0.25s;
  }
  .switch.on::before {
    background: linear-gradient(180deg, var(--color-honey-400), var(--color-honey-600));
  }
  .knob {
    position: absolute;
    top: 0.575rem;
    inset-inline-start: 0.2rem;
    width: 1.6rem;
    height: 1.6rem;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 2px 6px rgb(0 0 0 / 0.35);
    transition: translate 0.45s var(--ease-spring);
  }
  .on .knob {
    translate: 1.25rem 0;
  }
  /* In a right-to-left language the knob slides the other way (US-224). */
  :global([dir="rtl"]) .on .knob {
    translate: -1.25rem 0;
  }
</style>
