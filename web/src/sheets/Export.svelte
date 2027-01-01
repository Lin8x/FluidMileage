<script lang="ts">
  import { call } from "../lib/core";
  import { dist, drives, nPlaces } from "../lib/fmt";
  import { copy, KINDS, MAPS, MORE, saveFile } from "../lib/files";
  import { android } from "../lib/core";
  import { t } from "../lib/i18n";
  import { open, S, save } from "../lib/state.svelte";
  import type { Scope } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
  // raw = one group, so the "not counted" switch does not apply
  let { s }: { s: { title: string; scope: Scope; file?: string; raw?: boolean; flat?: boolean; places?: number } } = $props();
  const p = $derived(!!s.scope.places);
  let more = $state(false), sum = $state<{ n: number; mi: number } | null>(null), share = $state(android);
  const scope = $derived<Scope>({ ...s.scope, all: s.raw ? undefined : S.set.unc });
  $effect(() => {
    if (!p) call("totals", { ...(s.scope.day ? { a: s.scope.day, b: s.scope.day } : s.scope) }).then((r) => {
      const l = s.scope.key != null ? (s.scope.not ? r.no : r.yes).filter((x: { key: string }) => x.key === s.scope.key) : [S.set.unc ? { n: r.all.n, mi: r.all.mi } : { n: r.all.counted, mi: r.all.mi }];
      sum = s.scope.from ? null : l[0];
    });
  });
  const file = async (k: string) => saveFile(`${s.file ?? `${p ? "places" : "drives"}-${S.now}`}.${k}`, await call("export", { fmt: k, scope, title: s.title }), share);
  async function table() { const r = await call("copy_table", { scope }); await copy(r.text, t("Copied. Now paste it into your spreadsheet."), r.html); }
</script>

{#snippet row([k, name, hint]: [string, string, string])}<button class="li" onclick={() => file(k)}><Icon n="out" /><span class="sp"><b>{name}</b>{#if hint}<span class="dim sm">{hint}</span>{/if}</span></button>{/snippet}
<Sheet title={t("Export as file")}>
  <p class="dim">{s.title}{#if p}: {nPlaces(s.places ?? 0)}{:else if sum}: {drives(sum.n)}{s.scope.not ? "" : `, ${t("{x} counted", { x: dist(sum.mi) })}`}{/if}</p>
  <div>
    {#each KINDS as k (k[0])}{@render row(k)}{/each}
    {#if more}{#each [...(p ? MAPS : []), ...MORE] as k (k[0])}{@render row(k)}{/each}{:else}<Btn c="t" label={t("Show more kinds of files")} onclick={() => { more = true; }} />{/if}
  </div>
  <Btn c="w" g="copy" label={t("Or copy it for a spreadsheet")} onclick={table} />
  <div>
    {#if android}<Switch label={t("Send it to another app")} hint={t("Turn off to save it on this phone")} on={share} ontoggle={(v) => { share = v; }} />{/if}
    {#if !p}
      <Switch label={t("Put the same trips on one line")} hint={t("Turn off to see every drive with its number")} on={S.set.fold} ontoggle={(v) => save({ fold: v })} />
      {#if !s.raw}<Switch label={t("Add drives that are not counted")} on={S.set.unc} ontoggle={(v) => save({ unc: v })} />{/if}
    {/if}
    <Switch label={t("Hide my private places")} on={S.set.hide} ontoggle={(v) => save({ hide: v })} />
  </div>
  {#if !p && !S.set.me.n}<Btn c="t" label={t("Put my name on it")} onclick={() => open({ t: "me" })} />{/if}
</Sheet>
