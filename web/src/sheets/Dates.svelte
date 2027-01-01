<script lang="ts">
  import { t } from "../lib/i18n";
  import { dates, S, setPer } from "../lib/state.svelte";
  import type { Period } from "../lib/types";
  import { monthOf } from "../lib/dates";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  const p = dates(S.per, S.now);
  let a = $state(p.a), b = $state(p.b > S.now ? S.now : p.b);
  const last = (n: number): [Period, string] => [{ k: "r", n, o: 0 }, t("Last {n} days", { n })];
  const LIST: [Period, string][] = [[{ k: "r", n: 1, o: 0 }, t("Today")], [{ k: "r", n: 1, o: 1 }, t("Yesterday")], ...[3, 7, 14, 30, 90, 365].map(last), ...Array.from({ length: 25 }, (_, o): [Period, string] => [{ k: "m", o }, monthOf(o).name])];
  const same = (x: Period) => JSON.stringify(x) === JSON.stringify(S.per);
</script>

<Sheet title={t("Pick dates")}>
  <div class="two"><Field label={t("From")} type="date" max={S.now} bind:value={a} /><Field label={t("To")} type="date" max={S.now} bind:value={b} /></div>
  <Btn c="p w" label={t("Show these dates")} dis={!(a && b && a <= b)} onclick={() => setPer({ k: "c", a, b })} />
  <div><h2>{t("Or pick one")}</h2>{#each LIST as [x, n] (n)}<button class="li" aria-current={same(x) || undefined} onclick={() => setPer(x)}><b class="sp">{n}</b>{#if same(x)}<Icon n="check" />{/if}</button>{/each}</div>
</Sheet>
