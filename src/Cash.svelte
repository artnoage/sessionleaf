<script lang="ts">
  let {
    label,
    amount = $bindable(0),
    minimum = 0,
    required = true,
    unit = '€',
  }: { label: string; amount: number; minimum?: number; required?: boolean; unit?: string } = $props();
</script>

<label>
  {label}
  <div class="cash">
    <input
      type="number"
      step="0.01"
      min={minimum}
      max="100000000"
      {required}
      bind:value={
        () => (amount ? amount / 100 : undefined), (v) => (amount = Math.round((v || 0) * 100))
      }
      placeholder="0.00"
    /><span>{unit}</span>
  </div>
</label>
