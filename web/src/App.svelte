<script lang="ts">
  import { onMount, type Component } from "svelte";
  import { android, inApp, shell, call } from "./lib/core";
  import { add } from "./lib/dates";
  import { t } from "./lib/i18n";
  import { boot, firstSettings, go, open, S, shut, stepPer, tickDay, toDay, undo, type View } from "./lib/state.svelte";
  import * as remind from "./lib/remind";
  import * as track from "./lib/track";
  import * as updates from "./lib/updates";
  import type { Glyph } from "./lib/icons";
  import Icon from "./components/Icon.svelte";
  import Btn from "./components/Btn.svelte";
  import Days from "./pages/Days.svelte";
  import Totals from "./pages/Totals.svelte";
  import Places from "./pages/Places.svelte";
  import Settings from "./pages/Settings.svelte";
  import Setup from "./pages/Setup.svelte";
  import Drive from "./sheets/Drive.svelte";
  import Place from "./sheets/Place.svelte";
  import Company from "./sheets/Company.svelte";
  import Filter from "./sheets/Filter.svelte";
  import PlaceFilter from "./sheets/PlaceFilter.svelte";
  import Cost from "./sheets/Cost.svelte";
  import Calendar from "./sheets/Calendar.svelte";
  import Dates from "./sheets/Dates.svelte";
  import Export from "./sheets/Export.svelte";
  import Money from "./sheets/Money.svelte";
  import Remind from "./sheets/Remind.svelte";
  import Kinds from "./sheets/Kinds.svelte";
  import Paste from "./sheets/Paste.svelte";
  import Me from "./sheets/Me.svelte";
  import Help from "./sheets/Help.svelte";
  import Rules from "./sheets/Rules.svelte";
  import Log from "./sheets/Log.svelte";
  import Backup from "./sheets/Backup.svelte";
  import About from "./sheets/About.svelte";

  const TABS: [View, string, Glyph][] = [["days", t("Days"), "days"], ["totals", t("Totals"), "totals"], ["places", t("Places"), "places"], ["set", t("Settings"), "set"]];
  const PAGES = { days: Days, totals: Totals, places: Places, set: Settings };
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const SHEETS: Record<string, Component<any>> = { drive: Drive, place: Place, company: Company, filter: Filter, pfilter: PlaceFilter, cost: Cost, cal: Calendar, dates: Dates, save: Export, money: Money, remind: Remind, kinds: Kinds, paste: Paste, me: Me, help: Help, rules: Rules, log: Log, backup: Backup, about: About };
  const Page = $derived(PAGES[S.view]);
  let main = $state<HTMLElement>(), dark = $state(matchMedia("(prefers-color-scheme:dark)").matches), tx = 0, ty = 0;
  const theme = $derived(S.set.theme === "dark" || (S.set.theme !== "light" && dark) ? "dark" : "light");
  $effect(() => {
    document.documentElement.dataset.theme = theme;
    if (android) shell("bars", { dark: theme === "dark" }).catch(() => {});
  });
  // A new page starts at the top.
  $effect(() => { void [S.view, S.day, JSON.stringify(S.per)]; main?.scrollTo(0, 0); });
  $effect(() => { void JSON.stringify([S.set.rem, S.rev]); if (S.loaded && S.set.ready) remind.check().catch(() => {}); });
  $effect(() => { void S.set.auto; if (S.loaded && S.set.ready) track.sync().catch(() => {}); });

  async function start() {
    try {
      await boot();
      S.setup = !S.set.ready;
      await firstSettings();
      await track.pull().catch(() => {});
      if (!S.set.ready) return;
      updates.maybe();
      // Money rates are only needed when more than one kind of money is shown.
      if (inApp && (S.set.pay || S.set.costs)) shell<string>("fx").then((xml) => (xml ? call("fx", { xml }).then(boot) : null)).catch(() => {});
    } catch (e) { S.failed = String((e as Error).message ?? e); }
  }
  onMount(() => {
    start();
    const q = matchMedia("(prefers-color-scheme:dark)"), f = (e: MediaQueryListEvent) => (dark = e.matches);
    q.addEventListener("change", f);
    const beat = setInterval(() => { tickDay(); if (!document.hidden) track.pull().catch(() => {}); }, 15_000);
    return () => { q.removeEventListener("change", f); clearInterval(beat); };
  });
  function awake() { if (document.hidden || !S.loaded) return; tickDay(); track.pull().catch(() => {}); track.sync().catch(() => {}); remind.check().catch(() => {}); }
  const typing = (e: Event) => /INPUT|TEXTAREA|SELECT/.test((e.target as HTMLElement)?.tagName ?? "");
  const step = (back: number) => { if (S.view === "days") toDay(add(S.day, -back)); else if (S.view === "totals") stepPer(back); };
  function paste(e: ClipboardEvent) {
    const text = e.clipboardData?.getData("text");
    if (text && S.view === "places" && !S.sheet && !S.setup && !typing(e)) open({ t: "paste", what: "places", text });
  }
  function keys(e: KeyboardEvent) {
    if (S.sheet || S.setup || typing(e) || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === "ArrowLeft") step(1);
    else if (e.key === "ArrowRight") step(-1);
  }
  function swipe(e: TouchEvent) {
    const x = e.changedTouches[0].clientX - tx, y = e.changedTouches[0].clientY - ty;
    if (Math.abs(x) > 70 && Math.abs(y) < 50 && !S.sheet && !S.setup) step(x > 0 ? 1 : -1);
  }
  /** Android's back button: close what is open, then go to Days, then leave. */
  function goBack() {
    if (S.sheet) { shut(); return true; }
    if (S.setup || S.view === "days") return false;
    go("days");
    return true;
  }
  (window as unknown as Record<string, unknown>).fmBack = goBack;
</script>

<svelte:window onkeydown={keys} />
<svelte:document onvisibilitychange={awake} onpaste={paste} />

{#if S.failed}
  <div class="tour"><div class="mid"><div class="st"><h1>{t("We could not open your drives")}</h1><p>{S.failed}</p><p class="dim">{t("Your drives are still on this device. Close FluidMileage and open it again.")}</p></div></div><footer><Btn c="o" label={t("Try again")} onclick={() => { S.failed = ""; return start(); }} /></footer></div>
{:else if S.loaded}
  <div class="shell" inert={!!S.sheet || S.setup}>
    <nav aria-label={t("Pages")}>
      <div class="brand"><img src="./icon.svg" alt="" width="38" height="38" /><span>FluidMileage</span></div>
      {#each TABS as [k, name, g] (k)}<button class={{ last: k === "set" }} aria-current={S.view === k ? "page" : undefined} onclick={() => go(k)}><Icon n={g} /><span>{name}</span></button>{/each}
    </nav>
    <main id="main" class={{ duo: S.view === "days" || S.view === "totals" }} tabindex="-1" bind:this={main} ontouchstart={(e) => { tx = e.touches[0].clientX; ty = e.touches[0].clientY; }} ontouchend={swipe}><Page /></main>
  </div>
  {#if S.setup}<Setup />{/if}
  {#if S.sheet}{#key S.sheet}{const C = $derived(SHEETS[S.sheet.t])}<div class="new"><C s={S.sheet} /></div>{/key}{/if}
  {#if S.toast}{#key S.toast}<div id="toast" class={{ top: S.sheet || S.setup }} role="status"><span>{S.toast.text}</span>{#if S.toast.undo}<button onclick={undo}>{t("Undo")}</button>{/if}</div>{/key}{/if}
{/if}
