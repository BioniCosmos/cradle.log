<script lang="ts">
  import { Clock, Moon } from '@lucide/svelte'
  import * as Card from '#lib/components/ui/card/index.ts'
  import type { PageProps } from './$types'

  let { data }: PageProps = $props()
</script>

{#snippet dots(value: number, max: number)}
  <span class="flex gap-1.25">
    {#each { length: max } as _, i}
      <span class="size-4 rounded-full {i < value ? 'bg-primary' : 'bg-border'}"></span>
    {/each}
  </span>
{/snippet}
{#snippet clock(time: Temporal.ZonedDateTime)}
  <span class="flex items-center gap-1 text-sm text-muted-foreground">
    <Clock class="size-3.5" />
    <span>{time.toPlainTime().toString({ smallestUnit: 'minute' })}</span>
  </span>
{/snippet}

<div class="mx-auto max-w-3xl space-y-4 px-4 py-6 tabular-nums">
  <header class="flex items-end justify-between">
    <div>
      <h1 class="font-heading text-2xl">Log</h1>
      <p class="text-muted-foreground">Your latest health logs</p>
    </div>
    <Clock class="mb-1 size-5 text-muted-foreground/50" />
  </header>
  {#each data.logs as log}
    <Card.Root class="gap-3 text-base">
      <Card.Header>
        <Card.Title class="text-xl font-normal tracking-tight">{log.date}</Card.Title>
      </Card.Header>
      <Card.Content class="space-y-3">
        {#if log.sleep.length > 0}
          <div class="space-y-1">
            <div class="flex items-center gap-1 text-muted-foreground">
              <Moon class="size-4" />
              Sleep
            </div>
            <div class="grid grid-cols-2 gap-3">
              {#each log.sleep as sleep}
                <div class="space-y-2 rounded-xl bg-muted/50 p-2.5">
                  {@render clock(sleep.time)}
                  <div class="flex flex-wrap items-center gap-2">
                    <div class="font-semibold">{sleep.hours} hours</div>
                    {@render dots(sleep.quality ?? 0, 5)}
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {/if}
        {#if log.misc.length > 0}
          <div class="space-y-3">
            {#each log.misc as misc}
              <div class="space-y-1">
                {@render clock(misc.time)}
                <div class="space-y-2 rounded-xl bg-muted/50 p-2.5">
                  <div class="inline-grid grid-cols-[max-content_auto] items-center gap-2">
                    {#if misc.mood !== null}
                      <span class="text-muted-foreground">Mood</span>
                      {@render dots(misc.mood, 5)}
                    {/if}
                    {#if misc.behaviours.length > 0}
                      <span class="text-muted-foreground">Behaviours</span>
                      <ul class="flex gap-1 font-semibold text-secondary-foreground">
                        {#each misc.behaviours as behaviour}<li>#{behaviour}</li>{/each}
                      </ul>
                    {/if}
                  </div>
                  {#if misc.notes}
                    <blockquote class="border-l-2 border-primary/50 pl-2">{misc.notes}</blockquote>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </Card.Content>
    </Card.Root>
  {:else}
    <p class="py-16 text-center text-muted-foreground">
      No logs yet.
      <a href="/start" class="text-secondary-foreground hover:underline">Log your first one?</a>
    </p>
  {/each}
</div>
