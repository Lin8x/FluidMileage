<script lang="ts">
  let { label, hint = "", on, ontoggle }: { label: string; hint?: string; on: boolean; ontoggle: (v: boolean) => void } = $props();
</script>

<button type="button" class="sw" role="switch" aria-checked={on} onclick={() => ontoggle(!on)}>
  <span class="sp"><b>{label}</b>{#if hint}<br /><span class="dim sm">{hint}</span>{/if}</span><i></i>
</button>
