<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { t } from "../lib/i18n";
  import { shut } from "../lib/state.svelte";
  import Btn from "./Btn.svelte";
  // The one pop-up card: a title, the content, and the buttons that stay in view.
  let { title, children, foot }: { title: string; children: Snippet; foot?: Snippet } = $props();
  let head: HTMLElement, card: HTMLElement;
  onMount(() => {
    const back = document.activeElement as HTMLElement | null;
    head.focus();
    return () => queueMicrotask(() => { if (back?.isConnected) back.focus({ preventScroll: true }); });
  });
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") return shut();
    if (e.key !== "Tab") return;
    const l = [...card.querySelectorAll<HTMLElement>("button:not(:disabled):not([tabindex='-1']),input,select,textarea,a[href],summary")].filter((x) => x.offsetParent && !x.closest("fieldset:disabled"));
    const a = document.activeElement;
    if (e.shiftKey && (a === l[0] || a === head)) { e.preventDefault(); l.at(-1)?.focus(); }
    else if (!e.shiftKey && a === l.at(-1)) { e.preventDefault(); l[0]?.focus(); }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="ov" onpointerdown={(e) => { if (e.target === e.currentTarget) { e.preventDefault(); shut(); } }}>
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="sh" role="dialog" aria-modal="true" aria-label={title} bind:this={card} onkeydown={keys}>
    <header><h2 tabindex="-1" bind:this={head}>{title}</h2><Btn c="t" label={t("Close")} onclick={shut} /></header>
    <div class="bo">{@render children()}</div>
    {#if foot}<footer>{@render foot()}</footer>{/if}
  </div>
</div>
