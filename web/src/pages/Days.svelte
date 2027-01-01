<script lang="ts">
  import { android, call } from "../lib/core";
  import { add, at, clock, clockMs, long, say } from "../lib/dates";
  import { cash, dist, drives, hue, kindName, nPlaces, num, place, toU, unit } from "../lib/fmt";
  import { copy } from "../lib/files";
  import { region, t } from "../lib/i18n";
  import { dismiss, dueText } from "../lib/remind";
  import { dayWord, edit, open, S, toast, toDay } from "../lib/state.svelte";
  import { ask, pull } from "../lib/track";
  import type { Trip } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Dial from "../components/Dial.svelte";
  import Icon from "../components/Icon.svelte";
  import Tags from "../components/Tags.svelte";

  let trips = $state<Trip[]>([]), top = $state(0), dots = $state<Record<string, number>>({}), shown = $state(""), skipGap = $state<number[]>([]);
  const week = $derived(Array.from({ length: 7 }, (_, i) => add(S.day, i - at(S.day).getDay())));
  $effect(() => {
    void S.rev;
    const day = S.day;
    Promise.all([call("day", { day, today: S.now }), call("days", { a: week[0], b: week[6] })]).then(([d, w]) => {
      if (day !== S.day) return;
      trips = d.trips; dots = w; top = d.top; shown = day;
    }).catch((e) => toast(e.message));
  });
  const now = $derived(S.day === S.now);
  const live = $derived(now ? S.live : null);
  const counted = $derived(trips.filter((v) => !v.why));
  const mi = $derived(counted.reduce((s, v) => s + v.mi, 0) + (live?.mi ?? 0));
  const dialTop = $derived(Math.max(20, Math.ceil(toU(Math.max(top, mi)) / 20) * 20));
  const money = $derived(counted.reduce((s, v) => s + v.pay + v.cost, 0));
  const stops = $derived(new Set(trips.flatMap((v) => [v.pfrom, v.pto])).size);
  const fresh = $derived(new Set(trips.flatMap((v) => [...(v.fromUnknown ? [v.pfrom] : []), ...(v.toUnknown ? [v.pto] : [])])));
  const questions = $derived(fresh.size || trips.filter((v) => v.why === "ask").length);
  const left = $derived.by(() => {
    const m = new Map<string, number>();
    for (const v of trips) if (v.why && v.why !== "ask") { const k = v.why.startsWith("kind:") ? kindName(v.gk).toLowerCase() : v.why === "late" ? t("drives outside work hours") : v.why === "place" ? t("places you do not count") : t("drives you turned off"); m.set(k, (m.get(k) ?? 0) + 1); }
    return [...m].map(([k, n]) => (n > 1 ? `${k} (${n})` : k)).join(", ");
  });

  // The day as one list: a place, the drive, the next place...
  type Row = { k: string; r: "place"; id: number; name: string; when: string; co: { id: number; code: string } | null; fresh: boolean } | { k: string; r: "gap"; v: Trip; p: Trip } | { k: string; r: "drive"; v: Trip };
  const end = (v: Trip) => v.start + v.dur * 60_000;
  const rows = $derived.by(() => {
    const o: Row[] = [], seen = new Set<number>();
    const stop = (v: Trip, side: "from" | "to", when: string) => {
      const id = side === "from" ? v.pfrom : v.pto, isNew = !!v[`${side}Unknown`] && !seen.has(id), cid = v[`${side}Co`], c = !v[`${side}Hide`] && S.companies.find((x) => x.id === cid);
      seen.add(id);
      o.push({ k: `p${v.id}${side}`, r: "place", id, name: place(v, side), when, co: c ? { id: c.id, code: c.code } : null, fresh: isNew });
    };
    trips.forEach((v, i) => {
      const p = trips[i - 1];
      if (!p) stop(v, "from", t("left {time}", { time: clockMs(v.start) }));
      else if (p.pto === v.pfrom) stop(v, "from", t("{a} to {b}", { a: clockMs(end(p)), b: clockMs(v.start) }));
      else { stop(p, "to", t("got here {time}", { time: clockMs(end(p)) })); o.push({ k: `g${v.id}`, r: "gap", v, p }); stop(v, "from", t("left {time}", { time: clockMs(v.start) })); }
      o.push({ k: `d${v.id}`, r: "drive", v });
    });
    const e = trips.at(-1);
    if (e) stop(e, "to", live ? t("{a} to {b}", { a: clockMs(end(e)), b: clockMs(live.start) }) : t("got here {time}", { time: clockMs(end(e)) }));
    return o;
  });
  const extras = (v: Trip) => {
    if (!S.set.costs || !(v.parking || v.tolls)) return [];
    if (!v.park) return [t("parking not paid back")];
    return [v.parking ? t("parking {x}", { x: cash(v.parking, v.pcur) }) : "", v.tolls ? t("toll {x}", { x: cash(v.tolls, v.pcur) }) : ""].filter(Boolean);
  };
  const addDrive = (p?: Trip, to = "") => { const e = p ?? trips.at(-1); open({ t: "drive", from: e?.toName && !e.toUnknown ? e.toName : "", to, date: S.day, time: e ? clock24(end(e) + (p ? 20 : 30) * 60_000) : "09:00" }); };
  const clock24 = (ms: number) => { const d = new Date(ms); return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`; };
  const copyDay = async () => copy(await call("copy", { what: "day", day: S.day }), t("Copied {x}. Now paste it anywhere.", { x: drives(counted.length) }));
</script>

<h1 class="vh">{t("Your days")}</h1>
<div class="step">
  <Btn c="i" g="back" al={t("Go back one day")} onclick={() => toDay(add(S.day, -1))} />
  <button class="mid" aria-label={t("Pick a day. Showing {day}", { day: long(S.day) })} onclick={() => open({ t: "cal", day: S.day })}><b>{dayWord(S.day)}</b> <span class="dim">{say(S.day, { month: "long", day: "numeric" })}</span></button>
  <Btn c="i" g="next" al={t("Go forward one day")} dis={now} onclick={() => toDay(add(S.day, 1))} />
</div>
<div class="week">
  {#each week as d (d)}
    <button aria-current={d === S.day ? "date" : undefined} disabled={d > S.now} aria-label={long(d) + (dots[d] ? `, ${drives(dots[d])}` : "")} onclick={() => toDay(d)}>
      <span>{at(d).toLocaleDateString(region, { weekday: "narrow" })}</span><b class="num">{at(d).getDate()}</b><i class={{ on: dots[d] }}></i>
    </button>
  {/each}
</div>
{#if !now}<div class="mid1"><Btn c="t" label={t("Go to today")} onclick={() => toDay(S.now)} /></div>{/if}
{#if S.locOff}
  <div class="note row wrapr"><span class="sp"><b>{t("Location is off.")}</b> {t("Your drives are not being counted.")}</span><Btn c="o" label={t("Turn it on")} onclick={ask} /></div>
{/if}
{#if now}
  {#each S.due as k (k)}
    <div class="note row wrapr"><span class="sp">{dueText(k)}</span>{#if k === "main"}<Btn c="t" label={t("Go to Totals")} onclick={() => { dismiss(k); S.view = "totals"; }} />{/if}<Btn c="t" label={t("OK")} onclick={() => dismiss(k)} /></div>
  {/each}
{/if}

{#if shown}
{#key shown}
<div class="wide go-{S.dir || 'n'}">
  <div class="r">
    <Dial value={toU(mi)} top={dialTop} />
    <div class="read">
      <div class="big num">{num(toU(mi), 1)}<small>{t("{unit} counted", { unit: unit() })}</small></div>
      <p class="dim">{trips.length || live ? (money ? (S.set.pay ? t("About {x} back", { x: cash(money) }) : t("Parking and tolls: {x}", { x: cash(money) })) : "") : now ? t("No drives yet today") : t("No drives this day")}</p>
    </div>
    {#if trips.length}
      <div class={["ready", { q: questions > 0 }]}>
        <b>{questions ? t(questions === 1 ? "{n} question for you below" : "{n} questions for you below", { n: questions }) : live ? t("So far today") : now ? t("Your day is ready") : t("This day is ready")}</b>
        <span>{t("{places}, {drives}, {n} counted.", { places: nPlaces(stops), drives: drives(trips.length), n: counted.length })}{#if left}{" "}{t("Left out: {list}.", { list: left })}{/if}</span>
        {#if counted.length}
          <div class="pickr">
            <Btn g="copy" label={t("Copy")} onclick={copyDay} />
            <Btn g="out" c="p" label={t("Export as file")} onclick={() => open({ t: "save", title: long(S.day), file: `drives-${S.day}`, scope: { day: S.day }, flat: true })} />
          </div>
        {/if}
      </div>
    {/if}
  </div>
  <div class="l">
    {#if rows.length || live}
      <ul class="road">
        {#each rows as r, i (r.k)}
          {#if r.r === "place"}
            <li class="pl" style:--i={Math.min(i, 12)}><b>{r.name}</b> <span class="dim sm">{r.when}</span>{#if r.co}{" "}<span class="co c{hue(r.co.id)}">{r.co.code}</span>{/if}</li>
            {#if r.fresh}
              <li class="dr" style:--i={Math.min(i, 12)}><div class="ask"><b>{t("You stopped somewhere new. What is this place?")}</b><div class="pickr"><Btn c="p" label={t("Name it")} onclick={() => open({ t: "place", id: r.id })} /><Btn label={t("Skip")} onclick={() => edit("skip_place", { id: r.id })} /></div></div></li>
            {/if}
          {:else if r.r === "gap"}
            {#if !skipGap.includes(r.v.id)}<li class="gap" style:--i={Math.min(i, 12)}><button class="drive" onclick={() => addDrive(r.p, r.v.fromUnknown ? "" : r.v.fromName)}><span class="sp"><b>{t("Is a drive missing here?")}</b><br /><span class="dim sm">{t("Tap to add it")}</span></span><Icon n="plus" /></button></li>{/if}
          {:else if r.v.why === "ask" && !r.v.fromUnknown && !r.v.toUnknown}
            <li class="dr" style:--i={Math.min(i, 12)}><div class="ask"><div class="row"><b class="sp">{t("What was this drive for?")}</b><b class="num">{dist(r.v.mi)}</b></div><div class="pickr"><Btn c="p" label={t("Work")} onclick={() => edit("sort_trip", { id: r.v.id, kind: "work" })} /><Btn label={t("Personal")} onclick={() => edit("sort_trip", { id: r.v.id, kind: "personal" })} /></div></div></li>
          {:else}
            <li class="dr" style:--i={Math.min(i, 12)}><button class="drive" onclick={() => open({ t: "drive", id: r.v.id })}><span class="sp"><b>{kindName(r.v.gk)}</b> <span class="dim sm">{[t("{n} min", { n: r.v.dur }), ...extras(r.v)].join(", ")}</span><Tags v={r.v} /></span><span class="num">{dist(r.v.mi)}</span></button></li>
          {/if}
        {/each}
        {#if live}
          {#if !rows.length}<li class="pl"><b>{live.fromUnknown || !live.fromName ? t("New place") : place(live, "from")}</b> <span class="dim sm">{t("left {time}", { time: clock(live.hm) })}</span></li>{/if}
          <li class="dr go"><div class="live pulse"><div class="row"><b class="sp"><span class="dot"></span>{t("You are driving now")}</b><b class="num">{dist(live.mi)}</b></div><p class="sm">{t("Since {time}. When you stop, we fill in where you went.", { time: clock(live.hm) })}</p><Btn c="w" g="stop" label={t("Stop this drive")} onclick={() => pull(true)} /></div></li>
          <li class="pl"><b>{t("Now")}</b> <span class="dim sm">{t("still driving")}</span></li>
        {/if}
      </ul>
    {:else}
      <div class="empty"><p>{S.drives ? t("If you did drive, you can add it.") : android && S.set.auto ? t("Just start driving. Your drive will show up here by itself.") : t("Add your first drive, or bring in old ones from Settings.")}</p></div>
    {/if}
    <div class="acts"><Btn g="plus" c={rows.length ? "" : "p"} label={t("Add a drive")} onclick={() => addDrive()} /></div>
  </div>
</div>
{/key}
{/if}
