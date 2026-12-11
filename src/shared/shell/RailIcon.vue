<script setup lang="ts">
/* 侧栏动态图标。每个图标的部件各有一段短动画：悬停、键盘聚焦或成为当前页时播放一次；
   环标和自动刷新指示是常驻的慢速循环。系统开启「减少动态效果」时全部静止。 */
export type RailGlyph =
  | 'overview'
  | 'account'
  | 'model'
  | 'provider'
  | 'route'
  | 'groups'
  | 'gateway'
  | 'plugin'
  | 'threads'
  | 'pet'
  | 'maintenance'
  | 'settings'
  | 'ring'
  | 'pulse'
defineProps<{ name: RailGlyph; active?: boolean }>()
</script>

<template>
  <svg
    class="rail-icon"
    :class="[`glyph-${name}`, { 'is-active': active }]"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.8"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <template v-if="name === 'overview'">
      <rect class="tile" x="4" y="4" width="7" height="7" rx="1.6" />
      <rect class="tile" x="13" y="4" width="7" height="7" rx="1.6" />
      <rect class="tile" x="4" y="13" width="7" height="7" rx="1.6" />
      <rect class="tile" x="13" y="13" width="7" height="7" rx="1.6" />
    </template>
    <template v-else-if="name === 'account'">
      <circle class="head" cx="12" cy="8" r="3.6" />
      <path d="M5 20c.8-3.6 3.6-5.5 7-5.5s6.2 1.9 7 5.5" />
    </template>
    <template v-else-if="name === 'model'">
      <rect x="7" y="7" width="10" height="10" rx="1.6" />
      <rect
        class="core"
        x="10.2"
        y="10.2"
        width="3.6"
        height="3.6"
        fill="currentColor"
        stroke="none"
      />
      <path class="pins" d="M10 3v3M14 3v3M10 18v3M14 18v3M3 10h3M3 14h3M18 10h3M18 14h3" />
    </template>
    <template v-else-if="name === 'provider'">
      <g class="plug">
        <path d="M9 3v4M15 3v4" />
        <path d="M6 7h12v3a6 6 0 0 1-12 0z" />
      </g>
      <path d="M12 16v5" />
    </template>
    <template v-else-if="name === 'route'">
      <path d="M5.5 17.5c0-5.5 3.5-5.5 6.5-5.5s6.5 0 6.5-5.5" />
      <path
        class="packet"
        d="M5.5 17.5c0-5.5 3.5-5.5 6.5-5.5s6.5 0 6.5-5.5"
        pathLength="30"
        stroke-width="2.6"
      />
      <circle cx="5.5" cy="18.5" r="1.8" />
      <circle cx="18.5" cy="5.5" r="1.8" />
    </template>
    <template v-else-if="name === 'groups'">
      <path class="layer-top" d="M12 4l8 4-8 4-8-4z" />
      <path class="layer-mid" d="M4 12l8 4 8-4" />
      <path class="layer-low" d="M4 16l8 4 8-4" />
    </template>
    <template v-else-if="name === 'gateway'">
      <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
      <path class="prompt" d="M7.5 10l3 2.5-3 2.5" />
      <path class="cursor" d="M13 15h4" />
    </template>
    <template v-else-if="name === 'plugin'">
      <path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z" />
      <path class="check" d="M8.8 12.2l2.3 2.3 4.3-4.6" pathLength="1" />
    </template>
    <template v-else-if="name === 'threads'">
      <g class="loop">
        <path d="M3.5 12a8.5 8.5 0 1 0 2.6-6.1" />
        <path d="M3.5 4.5v3.8h3.8" />
      </g>
      <path class="hands" d="M12 7.5V12l3 2" />
    </template>
    <template v-else-if="name === 'pet'">
      <path
        class="heart"
        d="M12 20s-7.5-4.6-7.5-10.2A4.3 4.3 0 0 1 12 7.2a4.3 4.3 0 0 1 7.5 2.6C19.5 15.4 12 20 12 20z"
      />
    </template>
    <template v-else-if="name === 'maintenance'">
      <path
        class="wrench"
        d="M14.7 6.3a4 4 0 0 0-5.4 5.4L3.6 17.4a1.9 1.9 0 0 0 2.7 2.7l5.7-5.7a4 4 0 0 0 5.4-5.4l-2.5 2.5-2.3-.4-.4-2.3z"
      />
    </template>
    <template v-else-if="name === 'settings'">
      <g class="gear">
        <circle cx="12" cy="12" r="3" />
        <path
          d="M12 2.8v2.6M12 18.6v2.6M2.8 12h2.6M18.6 12h2.6M5.5 5.5l1.8 1.8M16.7 16.7l1.8 1.8M5.5 18.5l1.8-1.8M16.7 7.3l1.8-1.8"
        />
      </g>
    </template>
    <template v-else-if="name === 'ring'">
      <circle cx="12" cy="12" r="9.5" opacity=".35" />
      <path class="orbit" d="M12 2.5a9.5 9.5 0 0 1 9.5 9.5" stroke="var(--signal)" />
      <circle cx="12" cy="12" r="5" />
      <path d="M10.6 9.6l3.6 2.4-3.6 2.4z" fill="var(--signal)" stroke="none" />
    </template>
    <template v-else>
      <circle class="ping" cx="12" cy="12" r="6" />
      <circle cx="12" cy="12" r="2.4" fill="currentColor" stroke="none" />
    </template>
  </svg>
</template>

<style scoped>
.rail-icon {
  display: block;
  flex-shrink: 0;
  overflow: visible;
}
.rail-icon :is(rect, circle, path, g) {
  transform-box: fill-box;
  transform-origin: center;
}

/* 播放条件：悬停、键盘聚焦，或刚成为当前页。 */
:is(:hover, :focus-visible) > .rail-icon .tile,
.rail-icon.is-active .tile {
  animation: tile-pop 520ms cubic-bezier(0.3, 1.4, 0.5, 1) both;
}
.rail-icon .tile:nth-of-type(2) {
  animation-delay: 60ms;
}
.rail-icon .tile:nth-of-type(3) {
  animation-delay: 120ms;
}
.rail-icon .tile:nth-of-type(4) {
  animation-delay: 180ms;
}
@keyframes tile-pop {
  40% {
    transform: scale(0.55);
  }
}

:is(:hover, :focus-visible) > .rail-icon .head,
.rail-icon.is-active .head {
  animation: nod 560ms ease-in-out;
}
@keyframes nod {
  35% {
    transform: translateY(-2.2px);
  }
  70% {
    transform: translateY(0.6px);
  }
}

:is(:hover, :focus-visible) > .rail-icon .core,
.rail-icon.is-active .core {
  animation: core-pulse 640ms ease-in-out;
}
:is(:hover, :focus-visible) > .rail-icon .pins,
.rail-icon.is-active .pins {
  animation: pins-flash 640ms steps(2, jump-none) 2;
}
@keyframes core-pulse {
  45% {
    transform: scale(1.7) rotate(45deg);
  }
}
@keyframes pins-flash {
  50% {
    opacity: 0.25;
  }
}

:is(:hover, :focus-visible) > .rail-icon .plug,
.rail-icon.is-active .plug {
  animation: plug-in 620ms cubic-bezier(0.3, 1.3, 0.5, 1);
}
@keyframes plug-in {
  40% {
    transform: translateY(-3px);
  }
  70% {
    transform: translateY(1px);
  }
}

.rail-icon .packet {
  stroke-dasharray: 4 40;
  stroke-dashoffset: 44;
  opacity: 0;
}
:is(:hover, :focus-visible) > .rail-icon .packet,
.rail-icon.is-active .packet {
  animation: packet-run 760ms ease-in-out;
}
@keyframes packet-run {
  0% {
    opacity: 1;
    stroke-dashoffset: 4;
  }
  90% {
    opacity: 1;
  }
  100% {
    opacity: 0;
    stroke-dashoffset: -30;
  }
}

:is(:hover, :focus-visible) > .rail-icon .layer-top,
.rail-icon.is-active .layer-top {
  animation: lift-up 600ms ease-in-out;
}
:is(:hover, :focus-visible) > .rail-icon .layer-low,
.rail-icon.is-active .layer-low {
  animation: drop-down 600ms ease-in-out;
}
@keyframes lift-up {
  45% {
    transform: translateY(-2.4px);
  }
}
@keyframes drop-down {
  45% {
    transform: translateY(2px);
  }
}

:is(:hover, :focus-visible) > .rail-icon .prompt,
.rail-icon.is-active .prompt {
  animation: nudge 520ms ease-in-out;
}
:is(:hover, :focus-visible) > .rail-icon .cursor,
.rail-icon.is-active .cursor {
  animation: blink 420ms steps(1, end) 3;
}
@keyframes nudge {
  45% {
    transform: translateX(1.6px);
  }
}
@keyframes blink {
  50% {
    opacity: 0;
  }
}

.rail-icon .check {
  stroke-dasharray: 1;
}
:is(:hover, :focus-visible) > .rail-icon .check,
.rail-icon.is-active .check {
  animation: draw 560ms ease-out both;
}
@keyframes draw {
  from {
    stroke-dashoffset: 1;
  }
  to {
    stroke-dashoffset: 0;
  }
}

.rail-icon .hands {
  transform-box: view-box;
  transform-origin: 12px 12px;
}
:is(:hover, :focus-visible) > .rail-icon .hands,
.rail-icon.is-active .hands {
  animation: sweep 700ms cubic-bezier(0.4, 0, 0.2, 1);
}
:is(:hover, :focus-visible) > .rail-icon .loop,
.rail-icon.is-active .loop {
  animation: rewind 700ms cubic-bezier(0.4, 0, 0.2, 1);
}
@keyframes sweep {
  to {
    transform: rotate(360deg);
  }
}
@keyframes rewind {
  50% {
    transform: rotate(-28deg);
  }
}

:is(:hover, :focus-visible) > .rail-icon .heart,
.rail-icon.is-active .heart {
  animation: beat 820ms ease-in-out;
}
@keyframes beat {
  15% {
    transform: scale(1.2);
  }
  30% {
    transform: scale(0.96);
  }
  45% {
    transform: scale(1.12);
  }
  65% {
    transform: scale(1);
  }
}

:is(:hover, :focus-visible) > .rail-icon .wrench,
.rail-icon.is-active .wrench {
  animation: twist 640ms ease-in-out;
}
@keyframes twist {
  30% {
    transform: rotate(-24deg);
  }
  65% {
    transform: rotate(12deg);
  }
}

:is(:hover, :focus-visible) > .rail-icon .gear {
  animation: turn 700ms cubic-bezier(0.4, 0, 0.2, 1);
}
@keyframes turn {
  to {
    transform: rotate(90deg);
  }
}

/* 常驻循环：环标的轨道与自动刷新信号。 */
.rail-icon .orbit {
  transform-box: view-box;
  transform-origin: 12px 12px;
  animation: orbit 9s linear infinite;
}
@keyframes orbit {
  to {
    transform: rotate(360deg);
  }
}
.rail-icon .ping {
  animation: ping 2.4s ease-out infinite;
}
@keyframes ping {
  0% {
    transform: scale(0.45);
    opacity: 0.9;
  }
  70%,
  100% {
    transform: scale(1.25);
    opacity: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .rail-icon * {
    animation: none !important;
  }
}
</style>
