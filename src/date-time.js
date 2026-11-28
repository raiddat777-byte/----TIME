export const pad = (value) => String(value).padStart(2, '0')

export function calendarDate(year, month, day) {
  const date = new Date(0)
  date.setUTCFullYear(year, month, day)
  return date
}

export function monthDays(month) {
  const year = month.getUTCFullYear()
  const index = month.getUTCMonth()
  const leadingDays = calendarDate(year, index, 1).getUTCDay() || 7
  return Array.from({ length: 42 }, (_, day) => calendarDate(year, index, day + 1 - leadingDays))
}

export function formatTime(date) {
  return [date.getHours(), date.getMinutes(), date.getSeconds()].map(pad).join(':')
}

export function parseTime(text) {
  if (!/^\d{1,2}:\d{1,2}:\d{1,2}$/.test(text)) return null
  const parts = text.split(':').map(Number)
  return parts[0] < 24 && parts[1] < 60 && parts[2] < 60 ? parts : null
}

export function stepTime(parts, segment, amount) {
  const units = [3600, 60, 1]
  const seconds = parts[0] * 3600 + parts[1] * 60 + parts[2] + units[segment] * amount
  const wrapped = (seconds + 86400) % 86400
  return [Math.floor(wrapped / 3600), Math.floor(wrapped / 60) % 60, wrapped % 60]
}

export function localDateTime(day, parts) {
  const year = day.getUTCFullYear()
  const month = day.getUTCMonth()
  const date = day.getUTCDate()
  const local = new Date(0)
  local.setFullYear(year, month, date)
  local.setHours(...parts, 0)
  if (local.getFullYear() !== year || local.getMonth() !== month || local.getDate() !== date ||
      formatTime(local) !== parts.map(pad).join(':')) return null
  return local
}
