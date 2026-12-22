// Settings for Svelte transitions, switched off for people who ask their computer for less motion.
import { cubicOut, expoOut } from 'svelte/easing'

const calm = matchMedia('(prefers-reduced-motion: reduce)').matches

export const enter = { y: 16, duration: calm ? 0 : 520, easing: expoOut }
export const reveal = { duration: calm ? 0 : 320, easing: cubicOut }
export const move = { duration: calm ? 0 : 420, easing: expoOut }
export const smooth = calm ? 'auto' : 'smooth'
