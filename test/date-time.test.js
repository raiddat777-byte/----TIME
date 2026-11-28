import assert from 'node:assert/strict'
import test from 'node:test'
import { calendarDate, localDateTime, monthDays, parseTime, stepTime } from '../src/date-time.js'

test('calendar displays six Sunday-first weeks across month boundaries', () => {
  const days = monthDays(calendarDate(2026, 10, 1))
  assert.equal(days.length, 42)
  assert.equal(days[0].toISOString().slice(0, 10), '2026-10-25')
  assert.equal(days[34].toISOString().slice(0, 10), '2026-11-28')
  assert.equal(days[41].toISOString().slice(0, 10), '2026-12-05')
})

test('24-hour input rejects invalid times and spinner wraps at midnight', () => {
  assert.equal(parseTime('24:00:00'), null)
  assert.equal(parseTime('12:60:00'), null)
  assert.deepEqual(stepTime(parseTime('23:59:59'), 2, 1), [0, 0, 0])
  assert.deepEqual(stepTime(parseTime('00:00:00'), 1, -1), [23, 59, 0])
})

test('selected calendar day and time convert to the chosen local wall time', () => {
  const date = localDateTime(calendarDate(26, 10, 28), parseTime('16:22:30'))
  assert.deepEqual(
    [date.getFullYear(), date.getMonth(), date.getDate(), date.getHours(), date.getMinutes(), date.getSeconds()],
    [26, 10, 28, 16, 22, 30],
  )
})
