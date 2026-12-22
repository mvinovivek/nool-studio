<script>
  let { value, max, label = 'Pages checked' } = $props()
  let share = $derived(max ? value / max : 0)
</script>

<div class="meter" role="progressbar" aria-label={label} aria-valuenow={value} aria-valuemin="0" aria-valuemax={max}>
  <i style="transform: scaleX({share})"></i>
</div>

<style>
  .meter { width: 100%; height: 0.45rem; border-radius: 999px; background: var(--shell); overflow: hidden; }
  i { display: block; height: 100%; background: var(--grass); transform-origin: left; border-radius: inherit; transition: transform 0.9s var(--ease); animation: fill 1s var(--ease) backwards 0.2s; }
  @keyframes fill { from { transform: scaleX(0); } }
</style>
