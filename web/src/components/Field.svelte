<script lang="ts">
  type V = string | number | null | undefined;
  let { label, value = $bindable(), type = "text", ph = "", hint = "", opts, hideLabel = false, id, onchange, oninput, max }: {
    label: string; value: V; type?: string; ph?: string; hint?: string; opts?: [string | number, string][]; hideLabel?: boolean; id?: string; max?: string; onchange?: (v: string) => void; oninput?: (v: string) => void;
  } = $props();
  const num = $derived(type === "number");
</script>

<label class="f">
  <span class={{ vh: hideLabel }}>{label}</span>
  {#if opts}
    <select {id} value={String(value ?? "")} onchange={(e) => { value = e.currentTarget.value; onchange?.(e.currentTarget.value); }}>
      {#each opts as [k, l] (k)}<option value={String(k)}>{l}</option>{/each}
    </select>
  {:else}
    <input {id} type={num ? "text" : type} inputmode={num ? "decimal" : undefined} placeholder={ph} {max} autocomplete="off" value={value ?? ""} oninput={(e) => { value = e.currentTarget.value; oninput?.(e.currentTarget.value); }} onchange={(e) => onchange?.(e.currentTarget.value)} />
  {/if}
  {#if hint}<small class="dim">{hint}</small>{/if}
</label>
