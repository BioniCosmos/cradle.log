<script lang="ts">
  import type { KeyboardEventHandler } from 'svelte/elements'
  import { Badge } from '#lib/components/ui/badge/index.ts'
  import { style } from './ui/input/input.svelte'

  let {
    id,
    value = $bindable([]),
    placeholder,
    required = false,
  }: {
    id?: string
    value?: string[]
    placeholder?: string
    required?: boolean
  } = $props()
  let draft = $state('')

  function add() {
    const tag = draft.trim()
    if (tag !== '') {
      value.push(tag)
      draft = ''
    }
  }

  const onkeydown: KeyboardEventHandler<HTMLInputElement> = (e) => {
    if (e.key === 'Enter') {
      e.preventDefault()
      add()
    } else if (e.key === 'Backspace' && draft === '') {
      value.pop()
    }
  }
</script>

<div
  class={[
    style,
    'flex items-center gap-1 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
  ]}
>
  {#each value as tag}
    <Badge variant="secondary">{tag}</Badge>
  {/each}
  <input
    {id}
    class="size-full outline-none placeholder:text-muted-foreground"
    bind:value={draft}
    required={required && value.length === 0}
    placeholder={value.length === 0 ? placeholder : ''}
    onblur={add}
    {onkeydown}
  />
</div>
