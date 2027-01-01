<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/core";
  import { dayMs } from "../lib/dates";
  import { at, mapPlace } from "../lib/geo";
  import { TYPES, typeName } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { edit, shut, toast } from "../lib/state.svelte";
  import type { Place } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Combo from "../components/Combo.svelte";
  import Field from "../components/Field.svelte";
  import GMap from "../components/GMap.svelte";
  import Here from "../components/Here.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
  let { s }: { s: { id?: number } } = $props();
  // svelte-ignore state_referenced_locally
  const id = s.id;
  let o = $state<Place | null>(null), ready = $state(!id), d = $state({ name: "", addr: "", note: "", type: "Client", coName: "", num: "", hide: false, skip: false });
  onMount(async () => {
    if (!id) return;
    try { o = await call<Place>("place", { id }); } catch (e) { shut(); return toast((e as Error).message); }
    d = { name: o.unknown ? "" : o.name, addr: o.addr, note: o.note, type: o.unknown ? "Client" : o.type, coName: o.coName ?? "", num: o.unknown ? "" : o.num, hide: !!o.hide, skip: !!o.skip };
    ready = true;
  });
  const save = () => { const p = at(d.addr); return edit("save_place", { ...$state.snapshot(d), id, lat: p?.lat ?? null, lng: p?.lng ?? null }); };
</script>

{#snippet foot()}
  {#if id}<Btn c="d" g="trash" label={t("Delete")} onclick={() => edit("delete_place", { id })} />{/if}
  <Btn c="p" label={t("Save")} dis={!(d.name.trim() || d.addr.trim())} onclick={save} />
{/snippet}

<Sheet title={o?.unknown ? t("What is this place?") : id ? t("Change this place") : t("Add a place")} {foot}>
  {#if ready}
    {#if o?.unknown}<p>{t("You stopped here {day}. Give it a name and we will know it next time.", { day: dayMs(o.last) })}</p>{/if}
    <Field label={t("Name")} ph="Kiln Street Clinic" bind:value={d.name} />
    <div><Combo id="f-addr" label={t("Address")} bind:value={d.addr} src="addr" ph={t("Start typing")} /><Here onfound={(a) => { d.addr = a; }} /></div>
    <Combo id="f-co" label={t("Which company is it part of? (you can skip this)")} bind:value={d.coName} src="cos" ph={t("Pick a company or type a new one")} />
    <div class="two"><Field label={t("What kind of place?")} opts={TYPES.map((x) => [x, typeName(x)])} bind:value={d.type} /><Field label={t("Place number")} ph={t("Made for you")} hint={t("We make one. You can type your own.")} bind:value={d.num} /></div>
    <Field label={t("Note (you can skip this)")} ph={t("Gate code, where to park")} bind:value={d.note} />
    <div>
      <Switch label={t("Count drives here")} hint={d.skip ? t("Left out of your total") : t("Work drives here are in your total")} on={!d.skip} ontoggle={(x) => { d.skip = !x; }} />
      <Switch label={t("Keep this place private")} hint={t("Shows as “Private place” on your pages and in anything you copy")} on={d.hide} ontoggle={(x) => { d.hide = x; }} />
    </div>
    {#if o}<GMap url={mapPlace({ ...o, name: d.name, addr: d.addr })} pin={d.addr && o.lat != null ? mapPlace(o, true) : ""} />{/if}
  {/if}
</Sheet>
