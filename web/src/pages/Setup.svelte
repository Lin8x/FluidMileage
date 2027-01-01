<script lang="ts">
  import { call, android, phone } from "../lib/core";
  import { at, WHY, where } from "../lib/geo";
  import { cash, guessNote, unit } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { boot, open, S, save, toast } from "../lib/state.svelte";
  import { ask } from "../lib/track";
  import Btn from "../components/Btn.svelte";
  import Combo from "../components/Combo.svelte";
  import Dial from "../components/Dial.svelte";
  import Pay from "../components/Pay.svelte";
  import Picks from "../components/Picks.svelte";
  import Switch from "../components/Switch.svelte";

  const STEPS = ["start", ...(phone ? ["see"] : []), "home", "count", "money", "remind"];
  let i = $state(0), dir = $state<"r" | "l" | "n">("r"), home = $state(""), work = $state(""), bye = $state(false), mid: HTMLElement;
  let loc = $state<{ st: "" | "find" | "ok" | "no"; addr?: string; acc?: number; why?: string }>({ st: "" });
  const step = $derived(STEPS[i]), last = STEPS.length - 1;
  function to(n: number) {
    dir = n > i ? "r" : "l"; i = n;
    requestAnimationFrame(() => { mid.scrollTop = 0; mid.querySelector("h1")?.focus({ preventScroll: true }); });
  }
  async function yes() {
    await save({ auto: true });
    if (android && !(await ask().catch(() => false))) toast(t("You can turn this on later in Settings."));
    to(i + 1);
    if (!android || !S.locOff) look();
  }
  async function look() {
    loc = { st: "find" };
    try { const s = await where(); loc = { st: "ok", addr: s.addr, acc: s.acc }; } catch (e) { loc = { st: "no", why: WHY[String(e)] ?? WHY.off }; }
  }
  const here = (k: "home" | "work") => { const a = loc.addr ?? ""; if (k === "home") { home = a; if (work === a) work = ""; } else { work = a; if (home === a) home = ""; } document.getElementById(k === "home" ? "f-work" : "f-home")?.focus(); };
  async function done() {
    const spot = (a: string) => ({ lat: null, lng: null, ...at(a), addr: a.trim() });
    if (home.trim() || work.trim()) await call("setup_places", { home: spot(home), work: spot(work) });
    await save({ ready: true });
    await boot();
    S.view = "days"; S.day = S.now; S.dir = "f"; S.toast = null;
    bye = true;
    setTimeout(() => { S.setup = false; }, matchMedia("(prefers-reduced-motion:reduce)").matches ? 0 : 450);
  }
  const skip = async () => { if (!S.set.ready && !phone) await save({ auto: false }); await done(); };
</script>

<div class={["tour", { leave: bye }]} inert={bye || !!S.sheet} role="dialog" aria-modal="true" aria-label={t("Setup")}>
  <div class={["top", { off: !i }]}>
    <div class="row"><span class="sp dim">{i ? t("Step {a} of {b}", { a: i, b: last }) : ""}</span><Btn c="t" label={t("Skip")} onclick={skip} /></div>
    <div class="track"><i style:transform="scaleX({i / last})"></i><svg viewBox="0 0 88 50" style:left="calc({(i / last) * 100}% - {(i / last) * 2.2}em)" aria-hidden="true"><path d="M4 38V24L18 8h42l16 16h8v14Z" fill="var(--or)" /><circle cx="24" cy="39" r="9" fill="var(--ink)" /><circle cx="66" cy="39" r="9" fill="var(--ink)" /></svg></div>
  </div>
  <div class="mid" bind:this={mid}>
    {#key step}
      <div class="st a-{dir}">
        {#if step === "start"}
          <div class="hero"><Dial value={48} top={60} /></div>
          <h1 tabindex="-1">{t("Drive. We write it down.")}</h1>
          <p>{t("FluidMileage counts your miles for work. Then you send them to your company in one tap. It is free.")}</p>
        {:else if step === "see"}
          <div class="scene"><svg viewBox="0 0 350 200" aria-hidden="true"><path d="M0 128H350M0 52H350M150 0V148M260 0V148M50 0V148" stroke="var(--road)" stroke-width="15" /><path class="trail" pathLength="1" d="M50 128H150V52H300" fill="none" stroke="var(--or)" stroke-width="8" stroke-linejoin="round" stroke-linecap="round" /><circle cx="50" cy="128" r="9" fill="var(--bg)" stroke="var(--ink)" stroke-width="5" /><circle class="pin2" cx="300" cy="52" r="9" fill="var(--bg)" stroke="var(--ink)" stroke-width="5" /><g class="car"><rect x="-15" y="-9" width="30" height="18" rx="6" fill="var(--ink)" /><rect x="1" y="-6" width="7" height="12" rx="2" fill="var(--block)" /></g><g class="pop"><rect x="20" y="156" width="310" height="36" rx="10" fill="var(--bg)" /><text x="36" y="180">{t("Home to work")}</text><text x="314" y="180" text-anchor="end">8.0 {unit()}</text></g></svg></div>
          <h1 tabindex="-1">{t("Can we see when you drive?")}</h1>
          <p>{t("FluidMileage uses your location to find your drives, even when the app is closed or not in use. Your drives stay on this device. To turn a spot into an address, we ask Photon, an open map service.")}</p>
          {#if android}<p class="dim">{t("Your phone will ask you next. Pick “Allow all the time” so no drive is missed.")}</p>{/if}
        {:else if step === "home"}
          <h1 tabindex="-1">{t("Where do you live and work?")}</h1>
          <p>{t("Then we know these places on day one. You can skip this.")}</p>
          <div class="stk">
            {#if loc.st === "find"}<div class="ready pulse" role="status"><b><span class="dot"></span>{t("Finding where you are")}</b></div>
            {:else if loc.st === "no"}<div class="note" role="status"><p>{loc.why}</p><Btn c="t" label={t("Try again")} onclick={look} /></div>
            {:else if loc.st === "ok"}
              <div class="ready" role="status"><b>{home === loc.addr ? t("Home is filled in") : work === loc.addr ? t("Work is filled in") : t("You are here now")}</b><span>{loc.addr}{(loc.acc ?? 0) > 200 ? ` (${t("this may be a little off")})` : ""}</span>
                {#if home === loc.addr || work === loc.addr}<span class="dim sm">{t("You can type the other one, or skip it. We ask when you get there.")}</span>
                {:else}<div class="pickr"><Btn label={t("This is home")} onclick={() => here("home")} /><Btn label={t("This is work")} onclick={() => here("work")} /></div>{/if}
              </div>
            {:else}<div><Btn g="places" label={t("Find where I am now")} onclick={look} /></div>{/if}
            <Combo id="f-home" label={t("Home address")} bind:value={home} src="addr" ph={t("Start typing")} />
            <Combo id="f-work" label={t("Work address")} bind:value={work} src="addr" ph={t("Start typing")} />
          </div>
        {:else if step === "count"}
          <div class="scene"><svg viewBox="0 0 350 120" aria-hidden="true"><path d="M40 84H310" stroke="var(--road)" stroke-width="16" /><path class="trail" pathLength="1" d="M60 84H290" stroke="var(--or)" stroke-width="7" /><path d="M34 76V46l24-20 24 20v30Z" fill="var(--ink)" /><path d="M52 76V58h12v18Z" fill="var(--block)" /><path d="M270 76V22h44v54Z" fill="var(--ink)" /><path d="M279 32h8v8h-8ZM297 32h8v8h-8ZM279 48h8v8h-8ZM297 48h8v8h-8Z" fill="var(--block)" /></svg></div>
          <h1 tabindex="-1">{t("Should these drives count?")}</h1>
          <p>{t("Drives from one work place to the next always count. Many companies leave these two out. Ask yours if you are not sure.")}</p>
          <div><Switch label={t("Home to work")} on={S.set.toWork} ontoggle={(v) => save({ toWork: v })} /><Switch label={t("Work to home")} on={S.set.toHome} ontoggle={(v) => save({ toHome: v })} /></div>
        {:else if step === "money"}
          <h1 tabindex="-1">{t("Miles and money")}</h1>
          <div class="stk">
            <Picks label={t("Count distance in")} opts={[["mi", t("Miles")], ["km", t("Kilometers")]]} value={S.set.units} onpick={(v) => save({ units: v as "mi" | "km" })} />
            <Pay />
            {#if S.set.pay}{#if S.rate.ten != null}<p class="eg">{t("Drive 10 {unit}, get back about", { unit: unit() })} <b class="num">{cash(S.rate.ten)}</b></p>{/if}<p class="dim sm">{guessNote()}</p>
            {:else}<p class="eg">{t("OK. We count the miles and leave the money to your company.")}</p>{/if}
            <div><Switch label={t("My company pays me back for parking and tolls")} hint={t("Turn on to write down what you paid")} on={S.set.costs} ontoggle={(v) => save({ costs: v })} /></div>
          </div>
        {:else}
          <div class="scene"><svg class="bl" viewBox="0 0 320 130" aria-hidden="true"><g class="bell"><path d="M160 24c-22 0-32 16-32 36 0 24-10 28-10 34h84c0-6-10-10-10-34 0-20-10-36-32-36Z" fill="var(--or)" /><path d="M148 102a12 12 0 0 0 24 0Z" fill="var(--ink)" /></g></svg></div>
          <h1 tabindex="-1">{t("When should we remind you to send your miles?")}</h1>
          <Picks label={t("Reminder")} show={false} opts={[["day", t("Every day I drive")], ["week", t("Every week")], ["month", t("Every month")], ["", t("Never")]]} value={S.set.rem.often} onpick={(v) => save({ rem: { ...$state.snapshot(S.set.rem), often: v } })} />
        {/if}
      </div>
    {/key}
  </div>
  <footer>
    {#if i}<Btn label={t("Back")} onclick={() => to(i - 1)} />{/if}
    {#if step === "start"}<Btn c="o" label={t("Start")} onclick={() => to(1)} /><Btn c="t" label={t("I used it before")} onclick={() => open({ t: "backup", back: true })} />
    {:else if step === "see"}<Btn c="o" label={t("Yes, count my drives")} onclick={yes} /><Btn c="t" label={t("No, I will add them")} onclick={async () => { await save({ auto: false }); to(i + 1); }} />
    {:else if i === last}<Btn c="o" label={t("Finish")} onclick={done} />
    {:else}<Btn c="o" label={t("Next")} onclick={() => to(i + 1)} />{/if}
  </footer>
</div>
