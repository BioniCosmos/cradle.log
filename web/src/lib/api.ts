import ky from 'ky'

const client = ky.create({ prefix: '/api' })

export type LogIn = {
  time: string
  mood: number | null
  sleepHours: number | null
  sleepQuality: number | null
  behaviours: string[]
  illnesses: IllnessIn[]
  notes: string
}

export type IllnessIn = {
  diseases: string[]
  symptoms: string[]
  medications: string[]
  treatments: string[]
  pain: number | null
}

export type Log = {
  date: Temporal.PlainDate
  misc: LogMisc[]
  sleep: LogSleep[]
}

export type LogMisc = {
  time: Temporal.ZonedDateTime
  mood: number | null
  behaviours: string[]
  notes: string
}

export type LogSleep = {
  time: Temporal.ZonedDateTime
  hours: number
  quality: number | null
}

export type RawLog = {
  date: string
  misc: RawLogMisc[]
  sleep: RawLogSleep[]
}

export type RawLogMisc = {
  time: string
  mood: number | null
  behaviours: string[]
  notes: string
}

export type RawLogSleep = {
  time: string
  hours: number
  quality: number | null
}

export function createLog(log: LogIn) {
  return client.post('/log', {
    json: {
      ...log,
      time: Temporal.PlainDateTime.from(log.time).toZonedDateTime(Temporal.Now.timeZoneId()),
    },
  })
}

export async function queryLogs(): Promise<Log[]> {
  let logs = await client.get('/log').json<RawLog[]>()
  return logs.map(({ date, misc, sleep }) => ({
    date: Temporal.PlainDate.from(date),
    misc: misc.map(({ time, ...rest }) => ({ ...rest, time: Temporal.ZonedDateTime.from(time) })),
    sleep: sleep.map(({ time, ...rest }) => ({ ...rest, time: Temporal.ZonedDateTime.from(time) })),
  }))
}
