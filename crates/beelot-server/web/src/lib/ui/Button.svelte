<script lang="ts">
  // The one button of the app: a link when it has `href`, a button otherwise. Its material says how much it matters
  // (US-268, design-system/materials.css): primary is honey brass and is the one main action of a screen, secondary is card
  // stock, felt is cloth for the table, link is text (ghost is its older name), danger is clay. A press closes its edge.
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { sfx } from "$lib/audio/sfx";

  interface Props extends Omit<HTMLButtonAttributes, "children"> {
    variant?: "primary" | "secondary" | "felt" | "link" | "ghost" | "danger";
    size?: "lg" | "md" | "sm";
    href?: string;
    target?: string;
    rel?: string;
    download?: boolean | string;
    block?: boolean;
    busy?: boolean;
    /** What a busy button is doing, said politely: "Dealing". */
    busyLabel?: string;
    /** A suit or another mark, on a chip before the label. */
    icon?: Snippet;
    sound?: boolean;
    class?: string;
    element?: HTMLElement | null;
    children: Snippet;
  }

  let {
    variant = "primary",
    size = "md",
    href,
    download,
    block = false,
    busy = false,
    busyLabel,
    icon,
    sound = variant === "primary",
    class: extra = "",
    element = $bindable(null),
    children,
    onclick,
    ...rest
  }: Props = $props();

  const material = $derived(variant === "ghost" ? "link" : variant);

  function tap(event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement }) {
    if (sound) sfx.play("tap");
    onclick?.(event);
  }
</script>

{#if href}
  <a bind:this={element} {href} {download} class={[`btn ${material} ${size} ${extra}`, { block }]}  onclick={() => sound && sfx.play("tap")} aria-disabled={rest.disabled ? "true" : undefined} {...rest as any}>
    {#if icon}<span class="chip" aria-hidden="true">{@render icon()}</span>{/if}{@render children()}
  </a>
{:else}
  <button bind:this={element} type="button" class={[`btn ${material} ${size} ${extra}`, { block, busy }]}   disabled={rest.disabled || busy} aria-busy={busy || undefined} onclick={tap} {...rest}>
    {#if icon}<span class="chip" aria-hidden="true">{@render icon()}</span>{/if}{@render children()}{#if busy}<span class="deal" aria-hidden="true"><i></i><i></i><i></i></span>{/if}
  </button>
  {#if busyLabel}<span class="visually-hidden" role="status">{busy ? busyLabel : ""}</span>{/if}
{/if}

<style>
  .btn {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    border: 0;
    border-radius: var(--btn-radius, 1rem);
    font-weight: 650;
    letter-spacing: -0.01em;
    /* a long label (Dutch, or a larger font) wraps to a second line rather than push the button off the screen (US-204) */
    max-width: 100%;
    text-align: center;
    text-wrap: balance;
    text-decoration: none;
    cursor: pointer;
    user-select: none;
    transition:
      transform 0.45s var(--ease-spring),
      background 0.25s,
      box-shadow 0.25s,
      opacity 0.2s;
    -webkit-tap-highlight-color: transparent;
  }
  .btn:active:not(:disabled) {
    translate: 0 2px;
    transition-duration: 0.08s;
  }
  .btn:disabled,
  .btn[aria-disabled="true"] {
    opacity: 0.55;
    filter: saturate(0.2);
    cursor: not-allowed;
  }
  .block {
    display: flex;
    width: 100%;
  }
  .lg {
    min-height: 3.6rem;
    padding: 0 1.8rem;
    font-size: 1.1rem;
  }
  .md {
    min-height: 3rem;
    padding: 0 1.35rem;
    font-size: 1rem;
  }
  .sm {
    min-height: 2.75rem;
    padding: 0 1rem;
    font-size: 0.9rem;
  }
  /* A full-width button is as wide as its box, so its label needs no side padding to be centred: with it, a long label made the
     box wider than a 320 px screen. */
  .block {
    padding-inline: 1rem;
  }
  .primary {
    color: var(--color-on-honey);
    background: linear-gradient(180deg, var(--primary-top), var(--primary-mid) 55%, var(--primary-bottom));
    box-shadow:
      inset 0 1px 0 rgb(var(--gleam) / 0.65),
      0 4px 0 var(--primary-edge),
      0 12px 24px -12px rgb(233 152 27 / 0.8),
      var(--primary-glow, 0 0 0 transparent);
  }
  .primary:active:not(:disabled) {
    translate: 0 3px;
    box-shadow:
      inset 0 1px 0 rgb(var(--gleam) / 0.65),
      0 1px 0 var(--primary-edge);
  }
  .chip {
    display: inline-grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: 50%;
    background: rgb(var(--gleam) / 0.55);
  }
  /* A slow sheen across the primary button. */
  .primary::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: linear-gradient(110deg, transparent 35%, rgb(var(--tint) / 0.45) 50%, transparent 65%) no-repeat;
    background-size: 250% 100%;
    background-position: 150% 0;
    pointer-events: none;
  }
  :global([data-effects="full"]) .primary.lg::after {
    animation: sheen 4.5s ease-in-out infinite;
  }
  @keyframes sheen {
    0%, 70% { background-position: 150% 0; }
    100% { background-position: -50% 0; }
  }
  .secondary {
    color: var(--color-ink);
    background: linear-gradient(180deg, var(--stock-top), var(--stock-bottom));
    box-shadow:
      inset 0 0 0 1px rgb(var(--tint) / 0.12),
      0 2px 0 var(--stock-edge);
  }
  .secondary:active:not(:disabled) {
    box-shadow:
      inset 0 0 0 1px rgb(var(--tint) / 0.12),
      0 0 0 var(--stock-edge);
  }
  .felt {
    color: #fff;
    background: var(--felt-button);
    box-shadow:
      inset 0 0 0 1px var(--felt-line),
      inset 0 2px 4px rgb(0 0 0 / 0.3);
  }
  .link {
    min-width: 2.75rem;
    color: var(--text-honey-soft);
    background: transparent;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .link:hover:not(:disabled) {
    background: rgb(var(--honey-rgb) / 0.1);
  }
  .danger {
    color: #fff;
    background: var(--clay);
    box-shadow: 0 4px 0 var(--clay-edge);
  }
  /* Busy: three cards are dealt where the label was. The label stays for a screen reader. */
  .busy {
    color: transparent !important;
  }
  .busy .chip {
    visibility: hidden;
  }
  .deal {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.3rem;
  }
  .deal i {
    width: 0.8rem;
    height: 1.15rem;
    border-radius: 0.15rem;
    background: var(--deal-card, #12604f);
    box-shadow: 0 0 0 2px var(--deal-edge, #fffaf0), 0 2px 4px rgb(0 0 0 / 0.4);
  }
  :global([data-effects="full"]) .deal i {
    animation: dealt var(--deal-time, 0.9s) var(--ease-out-back) infinite;
  }
  :global([data-effects="full"]) .deal i:nth-child(2) {
    animation-delay: 0.12s;
  }
  :global([data-effects="full"]) .deal i:nth-child(3) {
    animation-delay: 0.24s;
  }
  @keyframes dealt {
    0%, 100% { translate: 0 0; }
    40% { translate: 0 -6px; rotate: 6deg; }
  }
  @media (forced-colors: active) {
    .btn {
      border: 1px solid ButtonBorder;
    }
    .link {
      border-color: transparent;
    }
    .busy {
      color: ButtonText !important;
    }
  }
</style>
