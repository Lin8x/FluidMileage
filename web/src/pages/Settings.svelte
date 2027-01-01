<script lang="ts">
  import { android, inApp, phone, shell } from "../lib/core";
  import { guessNote, rateSay } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { summary } from "../lib/remind";
  import { open, S, save } from "../lib/state.svelte";
  import { access, type Access } from "../lib/track";
  import Field from "../components/Field.svelte";
  import Icon from "../components/Icon.svelte";
  import Pay from "../components/Pay.svelte";
  import Picks from "../components/Picks.svelte";
  import Switch from "../components/Switch.svelte";
  let can = $state<Access | null>(null);
  $effect(() => { void S.rev; if (android) access().then((a) => { can = a; }).catch(() => {}); });
  const me = $derived([S.set.me.n, S.set.me.e, S.set.me.c1, S.set.me.c2].filter(Boolean).join(", "));
</script>

{#snippet li(to: string, name: string, hint: string, more: Record<string, unknown> = {})}
  <button class="li" onclick={() => open({ t: to, ...more })}><span class="sp"><b>{name}</b><span class="dim sm">{hint}</span></span><Icon n="next" /></button>
{/snippet}

<div class="go-{S.dir || 'n'} sets">
  <h1>{t("Settings")}</h1>
  <section class="sec inl">
    <Picks label={t("Count distance in")} opts={[["mi", t("Miles")], ["km", t("Kilometers")]]} value={S.set.units} onpick={(v) => save({ units: v as "mi" | "km" })} />
    <Pay />
    {#if S.set.pay}<p class="dim sm">{rateSay()}. {guessNote()}</p>{/if}
    <Picks label={t("Colors")} opts={[["system", t("Auto")], ["light", t("Light")], ["dark", t("Dark")]]} value={S.set.theme} onpick={(v) => save({ theme: v as "system" | "light" | "dark" })} />
  </section>
  <section>
    {#if phone}<Switch label={t("Find my drives for me")} hint={t("Turn off to add every drive yourself")} on={S.set.auto} ontoggle={(v) => save({ auto: v })} />
      {#if can && S.set.auto && !can.battery}<button class="li" onclick={() => shell("battery_ask")}><span class="sp"><b>{t("Let it keep working")}</b><span class="dim sm">{t("Your phone may stop it to save battery. Tap to allow it.")}</span></span><Icon n="next" /></button>{/if}
    {:else}<p class="note">{t("Your phone finds drives by itself. This computer cannot. To see your phone’s drives here, make a backup on your phone and bring it back here.")}</p>{/if}
    <Switch label={t("Count home to work")} on={S.set.toWork} ontoggle={(v) => save({ toWork: v })} />
    <Switch label={t("Count work to home")} on={S.set.toHome} ontoggle={(v) => save({ toHome: v })} />
    {@render li("remind", t("Reminders"), summary())}
    {@render li("kinds", t("Reasons for driving"), t("{list} and more", { list: S.set.kinds.slice(0, 3).map((k) => k.name).join(", ") }))}
  </section>
  <section>
    <h2>{t("Extra things")}</h2>
    <p class="dim sm">{t("These stay off until you want them.")}</p>
    <Switch label={t("My company pays me back for parking and tolls")} hint={t("Write down what you paid, and add it to your total")} on={S.set.costs} ontoggle={(v) => save({ costs: v })} />
    <Switch label={t("Type the numbers from my dashboard")} hint={t("Use your car’s odometer in place of GPS")} on={S.set.odo} ontoggle={(v) => save({ odo: v })} />
    <Switch label={t("Only count my work hours")} hint={t("Drives at other times are left out. You can still count one by hand.")} on={S.set.wh} ontoggle={(v) => save({ wh: v })} />
    {#if S.set.wh}
      <div class="hrs">
        <Picks label={t("Work days")} show={false} opts={[["week", t("Monday to Friday")], ["all", t("Every day")]]} value={S.set.wd} onpick={(v) => save({ wd: v })} />
        <div class="two"><Field label={t("Work starts")} type="time" value={S.set.wa} onchange={(v) => { if (v) save({ wa: v }); }} /><Field label={t("Work ends")} type="time" value={S.set.wb} onchange={(v) => { if (v) save({ wb: v }); }} /></div>
      </div>
    {/if}
  </section>
  <section>
    <h2>{t("Your information")}</h2>
    {@render li("me", t("Your name and car"), me || t("Goes on what you send"))}
    {@render li("paste", t("Bring in old drives"), t("From another app or a spreadsheet"), { what: "trips" })}
    {@render li("backup", t("Make a backup"), t("Saves a copy of everything"))}
    {@render li("backup", t("Bring back a backup"), t("From an old phone, or your other device"), { back: true })}
    {@render li("rules", t("Company rules and safety"), t("Tickets, locking and history"))}
    {@render li("help", t("Help"), t("Missing drives, wrong miles, sending"))}
    {@render li("about", t("About and updates"), S.update ? t("Version {x} is ready", { x: S.update }) : inApp ? t("Look for a new version") : t("Free and open source"))}
    <button class="li" onclick={() => { S.setup = true; }}><span class="sp"><b>{t("Do the setup again")}</b><span class="dim sm">{t("Takes one minute")}</span></span><Icon n="next" /></button>
  </section>
</div>
