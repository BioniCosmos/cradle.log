<script lang="ts">
  import { goto } from '$app/navigation'
  import { ClipboardList, Plus, X } from '@lucide/svelte'
  import { Checkbox as CheckboxPrimitive } from 'bits-ui'
  import type { Attachment } from 'svelte/attachments'
  import type { EventHandler } from 'svelte/elements'
  import { createLog, type IllnessIn, type LogIn } from '#lib/api.ts'
  import Rating from '#lib/components/Rating.svelte'
  import TagInput from '#lib/components/TagInput.svelte'
  import { Button } from '#lib/components/ui/button/index.ts'
  import { Checkbox } from '#lib/components/ui/checkbox/index.ts'
  import * as Drawer from '#lib/components/ui/drawer/index.ts'
  import * as Field from '#lib/components/ui/field/index.ts'
  import { Input } from '#lib/components/ui/input/index.ts'
  import { Textarea } from '#lib/components/ui/textarea/index.ts'

  const behaviours = [
    { value: 'late-night', label: 'Late night' },
    { value: 'alcohol', label: 'Alcohol' },
    { value: 'caffeine', label: 'Caffeine' },
    { value: 'smoking', label: 'Smoking' },
    { value: 'sedentary', label: 'Sedentary' },
    { value: 'exercise', label: 'Exercise' },
    { value: 'irregular-meals', label: 'Irregular meals' },
    { value: 'stress', label: 'Stress' },
  ]
  function emptyIllness(): IllnessIn {
    return { diseases: [], symptoms: [], medications: [], treatments: [], pain: null }
  }
  let log = $state<LogIn>({
    time: '',
    mood: null,
    sleepHours: null,
    sleepQuality: null,
    behaviours: [],
    illnesses: [],
    notes: '',
  })
  let saving = $state(false)
  let emptyError = $state(false)
  const empty = $derived(
    log.mood === null &&
      log.sleepHours === null &&
      log.sleepQuality === null &&
      log.behaviours.length === 0 &&
      log.illnesses.every(
        (illness) =>
          illness.diseases.length === 0 &&
          illness.symptoms.length === 0 &&
          illness.medications.length === 0 &&
          illness.treatments.length === 0 &&
          illness.pain === null,
      ) &&
      !log.notes.trim(),
  )

  const save: EventHandler<SubmitEvent, HTMLFormElement> = async function save(e) {
    e.preventDefault()
    if (empty) {
      emptyError = true
      return
    }
    emptyError = false
    saving = true
    try {
      await createLog(log)
      await goto('/log')
    } finally {
      saving = false
    }
  }

  const now: Attachment = () => {
    const time = Temporal.Now.plainDateTimeISO().toString({ smallestUnit: 'second' })
    log.time = time
  }
</script>

<Drawer.Root onOpenChange={() => (emptyError = false)}>
  <Drawer.Trigger>
    {#snippet child({ props })}
      <Button
        variant="ghost"
        size="icon-lg"
        aria-label="Log body data"
        title="Log body data"
        {...props}
      >
        <ClipboardList class="size-5" />
      </Button>
    {/snippet}
  </Drawer.Trigger>
  <Drawer.Content>
    <Drawer.Header>
      <Drawer.Title>Body record</Drawer.Title>
      <Drawer.Description>Log today's sleep, mood and how your body feels</Drawer.Description>
    </Drawer.Header>
    <form id="record" class="flex-1 overflow-y-auto p-4" onsubmit={save}>
      <Field.Group>
        <Field.Field>
          <Field.Label for="time">Record time</Field.Label>
          <Input
            id="time"
            type="datetime-local"
            step="1"
            required
            bind:value={log.time}
            {@attach now}
          />
        </Field.Field>
        <Field.Field>
          <Field.Label for="mood">Mood</Field.Label>
          <Rating id="mood" bind:value={log.mood} max={5} />
        </Field.Field>
        <Field.Field>
          <Field.Label for="sleep-hours">Sleep hours</Field.Label>
          <Input
            id="sleep-hours"
            type="number"
            min="0"
            max="24"
            step="0.5"
            required={log.sleepQuality !== null}
            bind:value={log.sleepHours}
          />
        </Field.Field>
        <Field.Field>
          <Field.Label for="sleep-quality">Sleep quality</Field.Label>
          <Rating id="sleep-quality" bind:value={log.sleepQuality} max={5} />
        </Field.Field>
        <Field.Set>
          <Field.Legend variant="label">Behaviours</Field.Legend>
          <CheckboxPrimitive.Group bind:value={log.behaviours}>
            {#snippet child({ props })}
              <Field.Group class="flex-row" {...props}>
                {#each behaviours as behaviour}
                  <Field.Field orientation="horizontal" class="w-fit">
                    <Checkbox id={behaviour.value} value={behaviour.value} />
                    <Field.Label for={behaviour.value} class="font-normal">
                      {behaviour.label}
                    </Field.Label>
                  </Field.Field>
                {/each}
              </Field.Group>
            {/snippet}
          </CheckboxPrimitive.Group>
        </Field.Set>
        <Field.Separator />
        <Field.Set>
          <Field.Legend>Illness</Field.Legend>
          <Field.Description>Any noticeable discomfort?</Field.Description>
          {#each log.illnesses as illness, i}
            <Field.Group class="rounded-lg bg-muted/50 p-4">
              <div class="flex items-center justify-between">
                <span
                  class="flex size-6 items-center justify-center rounded-full bg-primary text-primary-foreground"
                  >{i + 1}</span
                >
                <Button
                  type="button"
                  variant="outline"
                  size="icon-sm"
                  onclick={() => log.illnesses.splice(i, 1)}
                >
                  <X />
                </Button>
              </div>
              <Field.Field>
                <Field.Label for="illness-{i}-disease">Confirmed disease</Field.Label>
                <TagInput id="illness-{i}-disease" bind:value={illness.diseases} />
                <Field.Description>
                  Only if you have already confirmed what it is — e.g. hypertension, upper
                  respiratory infection. Leave blank if you're not sure.
                </Field.Description>
              </Field.Field>
              {@const required = illness.symptoms.length !== 0 || illness.pain !== null}
              <Field.Field>
                <Field.Label for="illness-{i}-symptoms">Symptoms</Field.Label>
                <TagInput id="illness-{i}-symptoms" bind:value={illness.symptoms} {required} />
              </Field.Field>
              <Field.Field>
                <Field.Label for="illness-{i}-pain">Pain level</Field.Label>
                <Rating id="illness-{i}-pain" bind:value={illness.pain} max={10} {required} />
              </Field.Field>
              <Field.Field>
                <Field.Label for="illness-{i}-medication">Medication</Field.Label>
                <TagInput id="illness-{i}-medication" bind:value={illness.medications} />
              </Field.Field>
              <Field.Field>
                <Field.Label for="illness-{i}-treatments">Treatments</Field.Label>
                <TagInput id="illness-{i}-treatments" bind:value={illness.treatments} />
              </Field.Field>
            </Field.Group>
          {/each}
          <Button
            type="button"
            variant="outline"
            size="sm"
            class="w-fit"
            onclick={() => log.illnesses.push(emptyIllness())}
          >
            <Plus data-icon="inline-start" />
            Add
          </Button>
        </Field.Set>
        <Field.Separator />
        <Field.Field>
          <Field.Label for="notes">Notes</Field.Label>
          <Textarea id="notes" placeholder="Anything else worth noting?" bind:value={log.notes} />
        </Field.Field>
      </Field.Group>
    </form>
    <Drawer.Footer>
      {#if emptyError && empty}
        <Field.Error>Fill in at least one field before saving.</Field.Error>
      {/if}
      <Button type="submit" form="record" disabled={saving}>Save record</Button>
    </Drawer.Footer>
  </Drawer.Content>
</Drawer.Root>
