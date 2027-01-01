<script lang="ts">
  import { call, type Json } from "../lib/core";
  import { say } from "../lib/dates";
  import { CATS, cash, drives, guessNote, kindName, km, num, place, toU, unit, whyText } from "../lib/fmt";
  import { copyDrives } from "../lib/files";
  import { CNT, HOWS } from "../lib/filters";
  import { t } from "../lib/i18n";
  import { unpack, type LL, type Route } from "../lib/map";
  import { summary } from "../lib/remind";
  import { dates, edit, open, range, S, setPer, stepPer, toast } from "../lib/state.svelte";
  import type { Cost, Scope, Sum } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Group from "../components/Group.svelte";
  import Icon from "../components/Icon.svelte";
  import Map from "../components/Map.svelte";
  import Picks from "../components/Picks.svelte";

  interface All { n: number; counted: number; mi: number; pay: number; cost: number; sent: number; ask: number; noTicket: number; askDay: string | null }
  let d = $state<{ all: All; yes: Sum[]; no: Sum[]; costs: Cost[]; costSum: number } | null>(null), routes = $state<Route[]>([]), scope = $state<Scope>({});
  const p = $derived(dates(S.per, S.now));
  const key = $derived(JSON.stringify(S.per) + JSON.stringify(S.f));
  let shown = $state("");
  $effect(() => {
    void S.rev;
    const s = range(), k = key;
    call("totals", { ...s }).then(async (r) => {
      // Costs can be in other money than the totals.
      const l: (number | null)[] = S.set.costs && r.costs.length ? await call("convert", { l: r.costs, to: S.set.cur }) : [];
      if (k !== key) return;
      d = { ...r, costs: S.set.costs ? r.costs : [], costSum: l.reduce((a: number, x) => a + (x ?? 0), 0) }; scope = s; shown = k;
    }).catch((e) => toast(e.message));
    call<Json[]>("routes", { ...s }).then((l) => {
      if (k !== key) return;
      routes = l.filter((r) => (r.fromLat != null && r.toLat != null) || r.path).map((r) => {
        const path = r.path ? unpack(r.path) : ([[r.fromLat, r.fromLng], [r.toLat, r.toLng]] as LL[]);
        return { path, n: r.n, exact: !!r.path, a: { name: place(r, "from"), at: r.fromLat != null ? [r.fromLat, r.fromLng] : path[0] }, b: { name: place(r, "to"), at: r.toLat != null ? [r.toLat, r.toLng] : path[path.length - 1] } } as Route;
      });
    }).catch(() => (routes = []));
  });
  const cur = (n: number) => S.per.k === "r" && S.per.n === n;
  const other = $derived(S.per.k !== "r" || ![1, 7, 30].includes(S.per.n));
  const nF = $derived(Object.values(S.f).filter(Boolean).length);
  const fText = $derived([S.f.q && `“${S.f.q}”`, S.companies.find((c) => String(c.id) === S.f.co)?.name, S.f.kind && (S.f.kind === "?" ? t("Needs an answer") : kindName(S.f.kind)), HOWS.find((x) => x[0] === S.f.how)?.[1], CNT.find((x) => x[0] === S.f.cnt)?.[1]].filter(Boolean).join(", "));
  const money = $derived(d ? d.all.pay + d.all.cost + d.costSum : 0);
  const out = $derived<Scope>({ ...scope, all: S.set.unc });
  const unsent = $derived(d ? d.all.counted - d.all.sent : 0);
  const end = $derived(p.b > S.now ? S.now : p.b);
  const catName = (c: string) => CATS.find((x) => x[0] === c)?.[1] ?? c;
</script>

{#snippet table(head: string, l: Sum[], not: boolean, title: (s: Sum) => string)}
  <div class="tb">
    <div class="tr th" aria-hidden="true"><span class="sp">{head}</span><span class="n1">{t("Drives")}</span><span class="n2">{km() ? t("Km") : t("Miles")}</span></div>
    {#each l as g (g.key)}<Group title={title(g)} sum={g} scope={{ ...scope, key: g.key, not }} />{/each}
    <div class="tr tt"><b class="sp">{t("Total")}</b><b class="n1 num">{num(l.reduce((a, g) => a + g.n, 0))}<span class="vh"> {t("drives")}</span></b><b class="n2 num">{num(toU(l.reduce((a, g) => a + g.mi, 0)), 1)}<span class="vh"> {unit()}</span></b></div>
  </div>
{/snippet}
{#snippet filter()}<Btn c="q" g="filter" label={nF ? t("Filter ({n} on)", { n: nF }) : t("Filter")} onclick={() => open({ t: "filter" })} />{/snippet}

<h1 class="vh">{t("Your totals")}</h1>
<div class="pickr seg chips" role="group" aria-label={t("Dates")}>
  {#each [1, 7, 30] as n (n)}<button class="pk" aria-pressed={cur(n)} onclick={() => setPer({ k: "r", n, o: 0 })}>{n === 1 ? t("Today") : t("{n} days", { n })}</button>{/each}
  <button class="pk" aria-pressed={other} onclick={() => open({ t: "dates" })}>{t("Other dates")}</button>
</div>
<div class="step">
  <Btn c="i" g="back" al={t("Go back in time")} onclick={() => stepPer(1)} />
  <button class="mid" aria-label={t("Pick dates. Showing {x}", { x: p.name })} onclick={() => open({ t: "dates" })}><b class={{ vh: !(S.per.k === "m" || (S.per.k === "r" && other)) }}>{p.name}</b> <span>{p.a === end ? say(p.a, { weekday: "long", month: "short", day: "numeric" }) : t("{a} to {b}", { a: say(p.a), b: say(end) })}</span></button>
  <Btn c="i" g="next" al={t("Go forward in time")} dis={S.per.k === "c" ? S.per.b >= S.now : !S.per.o} onclick={() => stepPer(-1)} />
</div>

{#if d && shown}
  {const a = $derived(d.all)}
  {#key shown}
  <div class="wide go-{S.dir || 'n'}">
    <div class="l">
      <div class="read tot">
        <div class="big num">{num(toU(a.mi), 0)}<small>{t("{unit} counted", { unit: unit() })}</small></div>
        {#if money}
          <p class="cash">{S.set.pay ? t("About {x} back", { x: cash(money) }) : d.costs.length ? t("Parking and other costs: {x}", { x: cash(money) }) : t("Parking and tolls: {x}", { x: cash(money) })}</p>
          {#if S.set.pay}<p class="dim sm">{guessNote()}</p>{/if}
        {/if}
        <Btn c="t" label={S.set.pay || S.set.costs ? t("Change money") : t("Show money")} onclick={() => open({ t: "money" })} />
      </div>
      {#if a.counted}
        <div class="acts"><Btn g="copy" c="p" label={t("Copy it all")} onclick={() => copyDrives(out, drives(S.set.unc ? a.n : a.counted))} /><Btn g="out" label={t("Export as file")} onclick={() => open({ t: "save", title: p.name, scope })} /></div>
      {/if}
      {#if nF}<p class="note">{t("Showing only: {x}.", { x: fText })} <Btn c="t" label={t("Show everything")} onclick={() => { S.f = {}; }} /></p>{/if}
      {#if a.ask}<p class="note row"><span class="sp">{t(a.ask === 1 ? "{n} drive needs an answer. Not counted yet." : "{n} drives need an answer. Not counted yet.", { n: num(a.ask) })}</span><Btn c="t" label={t("Answer now")} onclick={() => { if (a.askDay) { S.day = a.askDay; S.view = "days"; } }} /></p>{/if}
      {#if S.set.needT && a.noTicket}<p class="note row"><span class="sp">{t(a.noTicket === 1 ? "{n} drive has no ticket number." : "{n} drives have no ticket number.", { n: num(a.noTicket) })}</span><Btn c="t" label={t("Show them")} onclick={() => { S.f = { cnt: "nt" }; }} /></p>{/if}
      {#if a.counted}
        <section>
          <div class="row hd"><h2 class="sp">{t("Counted")}</h2>{@render filter()}</div>
          <Picks label={t("Group")} show={false} c="two2" opts={[["kind", t("By reason")], ["co", t("By company")]]} value={S.group} onpick={(v) => { S.group = v; }} />
          {#key scope.group}{@render table(scope.group === "co" ? t("Company") : t("Reason"), d.yes, false, (g) => (scope.group === "co" ? g.label || t("No company") : kindName(g.key)))}{/key}
        </section>
      {:else}
        <div class="empty"><p>{a.n ? t("No counted drives here.") : nF ? t("No drives match your filter.") : t("No drives in these dates.")}</p>{#if a.n || nF}{@render filter()}{/if}</div>
      {/if}
      {#if d.no.length}
        <section><h2>{t("Not counted")}</h2><p class="dim sm">{t("These are left out of your total.")}</p>{@render table(t("Why"), d.no, true, (g) => whyText(g.key))}</section>
      {/if}
      {#if S.set.costs}
        <section>
          <h2>{t("Parking and other costs")}</h2>
          {#if a.cost}<div class="li"><span class="sp"><b>{t("Parking and tolls on your drives")}</b></span><b class="num">{cash(a.cost)}</b></div>{/if}
          {#each d.costs as x (x.id)}<button class="li" onclick={() => open({ t: "cost", cost: x })}><span class="sp"><b>{catName(x.cat)}</b><span class="dim sm">{say(x.day)}{x.note ? `, ${x.note}` : ""}</span></span><b class="num">{cash(x.amt, x.cur)}</b></button>{/each}
          <div class="acts"><Btn g="plus" label={t("Add a cost")} onclick={() => open({ t: "cost" })} /></div>
        </section>
      {/if}
      <section>
        {#if a.counted}
          <button class="li" disabled={!unsent} onclick={() => edit("send", { ...scope })}><Icon n="check" /><span class="sp"><b>{unsent ? t("I sent these") : t("You sent all of these")}</b><span class="dim sm">{unsent ? (S.set.lock ? t("Marks {x} as sent, and locks them", { x: drives(unsent) }) : t("Marks {x} as sent", { x: drives(unsent) })) : S.set.lock ? t("They are locked so nothing changes by mistake") : ""}</span></span></button>
        {/if}
        <button class="li" onclick={() => open({ t: "remind" })}><Icon n="bell" /><span class="sp"><b>{t("Remind me to send this")}</b><span class="dim sm">{summary()}</span></span><Icon n="next" /></button>
      </section>
    </div>
    <div class="r">
      {#if routes.length}<section><h2>{t("Where you drove")}</h2><Map {routes} label={t("Map of where you drove")} /><p class="dim sm">{t("A thicker line means you drove it more. Orange is the most.")}</p></section>{/if}
    </div>
  </div>
  {/key}
{/if}
