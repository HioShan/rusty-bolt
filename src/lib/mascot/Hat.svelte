<script lang="ts">
  import type { Hat } from "./calendar";
  let { hat }: { hat: Hat } = $props();
</script>

<!-- Общая система координат с головкой болта. -->
<g stroke="#1c222a" stroke-width="3.5" stroke-linejoin="round" stroke-linecap="round">
  {#if hat === "winter"}
    <path fill="#d13736" d="M47 42Q60 1 124 5Q184 2 212 43L190 38L185 47Z"/>
    <path fill="#962839" stroke="none" d="M146 12Q182 20 187 38L168 38Z"/>
    <circle cx="211" cy="43" r="13" fill="#fff9ee"/>
    <path fill="#fff9ee" d="M47 33Q116 23 190 33Q202 35 198 47Q197 54 187 53Q110 46 48 53Q35 53 38 41Q39 35 47 33Z"/>
  {:else if hat === "cap"}
    <path fill="#3275ad" d="M56 42Q62 5 119 5Q174 5 185 42Z"/>
    <path fill="#5397d7" d="M85 40Q87 12 119 5Q149 12 151 40Z"/>
    <ellipse cx="119" cy="6" rx="8" ry="3" fill="#20486c"/>
    <path fill="#24537b" d="M59 40Q141 29 197 39Q226 46 206 52L57 47Z"/>
    <path stroke="#fff" fill="none" d="M110 19L104 24L110 29M125 19L131 24L125 29"/>
  {:else if hat === "beret"}
    <path fill="#76405b" d="M53 39Q26 10 101 10L160 6Q221 7 191 33L175 44Z"/>
    <path fill="#b36b88" stroke="none" d="M51 25Q56 12 132 12Q82 16 51 25"/>
    <path fill="#4a3246" d="M53 35Q120 28 186 34L182 45Q108 39 55 46Z"/>
    <path fill="#ffce71" d="M88 15L99 21L99 31L88 37L77 31L77 21Z"/>
    <circle cx="88" cy="26" r="4" fill="#774535"/>
  {:else if hat === "helmet"}
    <path fill="#e99a19" d="M45 42Q48 7 119 7Q184 7 193 42Z"/>
    <path fill="#ffd65d" d="M101 37L106 4H134L140 37Z"/>
    <path fill="none" d="M72 18L68 32M166 18L171 32"/>
    <path fill="#ffbf35" d="M37 39Q120 33 203 39L206 49Q120 44 34 49Z"/>
    <path stroke="#fff0a1" d="M50 42L119 39"/>
  {:else if hat === "pilot"}
    <path fill="#975332" d="M45 46Q56 4 120 6Q177 4 195 46L200 85L183 82L171 45H69L56 82L40 85Z"/>
    <path stroke="#dec093" stroke-width="8" d="M49 32Q120 21 191 32"/>
    {#each [89,151] as x}
      <ellipse cx={x} cy="32" rx="27" ry="18" fill="#ffce7b"/>
      <ellipse cx={x} cy="32" rx="21" ry="13" fill="#48849e"/>
      <path d="M{x-13} 32L{x-4} 25" stroke="#dcfaff" stroke-width="5"/>
    {/each}
  {:else if hat === "summer"}
    <path fill="#f3bd62" d="M58 40L68 16Q120 4 172 16L182 40Z"/>
    <path fill="#378d89" d="M61 30Q120 21 179 30L182 40H58Z"/>
    <path fill="#ffe2a1" d="M25 51Q31 34 120 34T215 51Q118 44 25 51Z"/>
  {:else if hat === "graduate"}
    <path fill="#324464" d="M61 21H179V49Q120 37 61 49Z"/>
    <path fill="#455b82" d="M18 22L120 3L222 22L120 41Z"/>
    <path stroke="#ecad35" fill="none" d="M120 21L207 31V66"/>
    <path fill="#ffc85c" d="M207 58L215 79H199Z"/>
    <circle cx="120" cy="21" r="4" fill="#ffc85c"/>
  {:else if hat === "witch"}
    <path fill="#604384" d="M63 40Q85 0 165 4L147 13L176 40Z"/>
    <path fill="#e7833c" d="M76 25H160L174 38H65Z"/>
    <path fill="#473064" d="M22 42Q119 28 218 42Q201 60 120 49Q41 58 22 42Z"/>
    <rect x="110" y="23" width="21" height="15" rx="3" fill="#ffd46a"/>
  {:else if hat === "hearts"}
    {#each [75, 165] as x}
      <g transform="translate({x} 18)">
        <path d="M0 19V9"/>
        <path fill="#f46779" d="M0 13C-36 -6 -10 -24 0 -10C10 -24 36 -6 0 13Z"/>
      </g>
    {/each}
  {/if}
</g>
