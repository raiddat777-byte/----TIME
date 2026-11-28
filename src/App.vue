<script setup>
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue'
import AnalogClock from './AnalogClock.vue'
import CalendarIcon from './CalendarIcon.vue'
import { calendarDate, formatTime, localDateTime, monthDays, pad, parseTime, stepTime } from './date-time.js'

const weekdays = ['日', '月', '火', '水', '木', '金', '土']
const now = ref(new Date())
const toCalendar = (date) => calendarDate(date.getFullYear(), date.getMonth(), date.getDate())
const toMonth = (date) => calendarDate(date.getUTCFullYear(), date.getUTCMonth(), 1)
const allowedDay = (date) => date.getUTCFullYear() >= 1 && date.getUTCFullYear() <= 9999
const selected = ref(toCalendar(now.value))
const month = ref(toMonth(selected.value))
const cursor = ref(selected.value)
const editing = ref(false)
const dateEdited = ref(false)
const timeText = ref(formatTime(now.value))
const clockParts = ref(parseTime(timeText.value))
const segment = ref(0)
const timeInput = ref(null)
const calendar = ref(null)
const ready = ref(false)
const saving = ref(false)
const error = ref('')
let timer
let offset = 0

const days = computed(() => monthDays(month.value))
const monthLabel = computed(() => `${month.value.getUTCFullYear()}年${month.value.getUTCMonth() + 1}月`)
const dateLabel = (date) => `${date.getUTCFullYear()}年${date.getUTCMonth() + 1}月${date.getUTCDate()}日`
const inMonth = (date) => date.getUTCMonth() === month.value.getUTCMonth()
const shiftedMonth = (delta) => calendarDate(month.value.getUTCFullYear(), month.value.getUTCMonth() + delta, 1)

function tick() {
  now.value = new Date(Date.now() + offset)
  const today = toCalendar(now.value)
  if (!dateEdited.value && +selected.value !== +today && allowedDay(today)) {
    if (+month.value === +toMonth(selected.value)) {
      month.value = toMonth(today)
      cursor.value = today
    }
    selected.value = today
  }
  if (!editing.value) {
    timeText.value = formatTime(now.value)
    clockParts.value = parseTime(timeText.value)
  }
}

onMounted(async () => {
  try {
    const saved = await invoke('load_offset')
    if (saved !== null && (!Number.isSafeInteger(saved) || !allowedDay(toCalendar(new Date(Date.now() + saved))))) {
      throw new Error('保存された日時が範囲外です。')
    }
    offset = saved ?? 0
    tick()
  } catch (reason) {
    error.value = `保存された日時を読み込めませんでした: ${reason}`
  } finally {
    ready.value = true
    timer = setInterval(tick, 100)
  }
})
onUnmounted(() => clearInterval(timer))

function browse(delta) {
  const next = shiftedMonth(delta)
  if (!allowedDay(next)) return
  month.value = next
  cursor.value = +toMonth(selected.value) === +next ? selected.value : next
}

async function selectDay(day) {
  const moveFocus = !inMonth(day)
  dateEdited.value = true
  selected.value = day
  cursor.value = day
  month.value = toMonth(day)
  if (moveFocus) {
    await nextTick()
    calendar.value.querySelector(`[data-day="${+day}"]`)?.focus()
  }
}

async function navigateDays(event, day) {
  const movement = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7,
    Home: -day.getUTCDay(), End: 6 - day.getUTCDay() }[event.key]
  if (movement === undefined) return
  event.preventDefault()
  const next = calendarDate(day.getUTCFullYear(), day.getUTCMonth(), day.getUTCDate() + movement)
  if (!allowedDay(next)) return
  cursor.value = next
  month.value = toMonth(next)
  await nextTick()
  calendar.value.querySelector(`[data-day="${+next}"]`)?.focus()
}

function trackSegment() {
  const position = timeInput.value.selectionStart ?? 0
  segment.value = Math.min(2, timeText.value.slice(0, position).split(':').length - 1)
}

function freezeTime() {
  if (!editing.value) {
    tick()
    editing.value = true
  }
}

function editTime(event) {
  editing.value = true
  timeText.value = event.target.value
  const parts = parseTime(timeText.value)
  if (parts) clockParts.value = parts
}

async function adjustTime(amount) {
  freezeTime()
  const parts = parseTime(timeText.value)
  if (!parts) {
    error.value = '時刻を 24 時間表記（例: 16:22:30）で入力してください。'
    timeInput.value.focus()
    return
  }
  const active = segment.value
  clockParts.value = stepTime(parts, active, amount)
  timeText.value = clockParts.value.map(pad).join(':')
  error.value = ''
  await nextTick()
  timeInput.value.focus()
  timeInput.value.setSelectionRange(active * 3, active * 3 + 2)
}

function timeKey(event) {
  if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return
  event.preventDefault()
  trackSegment()
  void adjustTime(event.key === 'ArrowUp' ? 1 : -1)
}

async function closeDialog() {
  if (saving.value) return
  try {
    await getCurrentWindow().close()
  } catch (reason) {
    error.value = `画面を閉じられませんでした: ${reason}`
  }
}

async function apply() {
  if (!ready.value || saving.value) return
  if (editing.value || dateEdited.value) {
    const realTime = Date.now()
    if (!editing.value) tick()
    const parts = parseTime(timeText.value)
    if (!parts) {
      error.value = '時刻を 24 時間表記（例: 16:22:30）で入力してください。'
      timeInput.value.focus()
      return
    }
    const dateTime = localDateTime(selected.value, parts)
    if (!dateTime) {
      error.value = '選択した日付では、その時刻を設定できません。'
      timeInput.value.focus()
      return
    }
    saving.value = true
    try {
      await invoke('save_offset', { offset: +dateTime - realTime })
    } catch (reason) {
      error.value = `日時を保存できませんでした: ${reason}`
      return
    } finally {
      saving.value = false
    }
  }
  await closeDialog()
}

async function openSettings() {
  try {
    await invoke('open_calendar_settings')
  } catch (reason) {
    error.value = `地域設定を開けませんでした: ${reason}`
  }
}
</script>

<template>
  <main class="dialog" aria-labelledby="dialog-title" @keydown.esc.prevent="closeDialog">
    <header class="titlebar" data-tauri-drag-region>
      <CalendarIcon />
      <h1 id="dialog-title">日付と時刻の設定</h1>
      <button class="close" type="button" aria-label="閉じる" @click="closeDialog">
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m2 2 12 12M14 2 2 14" /></svg>
      </button>
    </header>

    <form class="content" @submit.prevent="apply">
      <p class="intro">日付と時刻を設定できます。</p>
      <div class="editors">
        <section aria-labelledby="date-label">
          <h2 id="date-label">日付(D):</h2>
          <div class="calendar">
            <div class="month-nav">
              <button type="button" aria-label="前の月" :disabled="!ready || !allowedDay(shiftedMonth(-1))" @click="browse(-1)">
                <span class="triangle left" aria-hidden="true"></span>
              </button>
              <span id="calendar-month" aria-live="polite">{{ monthLabel }}</span>
              <button type="button" aria-label="次の月" :disabled="!ready || !allowedDay(shiftedMonth(1))" @click="browse(1)">
                <span class="triangle right" aria-hidden="true"></span>
              </button>
            </div>
            <table ref="calendar" aria-labelledby="calendar-month">
              <thead><tr><th v-for="day in weekdays" :key="day" scope="col">{{ day }}</th></tr></thead>
              <tbody>
                <tr v-for="week in 6" :key="week">
                  <td v-for="day in days.slice((week - 1) * 7, week * 7)" :key="+day">
                    <button type="button" class="day" :class="{ outside: !inMonth(day) }"
                      :data-day="+day" :aria-label="dateLabel(day)" :aria-pressed="+day === +selected"
                      :tabindex="+day === +cursor ? 0 : -1" :disabled="!ready || !allowedDay(day)"
                      @click="selectDay(day)" @keydown="navigateDays($event, day)">
                      {{ day.getUTCDate() }}
                    </button>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        <section class="time" aria-labelledby="time-label">
          <h2><label id="time-label" for="clock-time">時刻(T):</label></h2>
          <AnalogClock :parts="clockParts" />
          <div class="time-control">
            <input id="clock-time" ref="timeInput" type="text" spellcheck="false" autocomplete="off"
              :value="timeText" :disabled="!ready || saving" aria-describedby="time-format"
              @input="editTime" @beforeinput="freezeTime" @click="trackSegment"
              @keyup="trackSegment" @keydown="timeKey" />
            <span id="time-format" class="sr-only">24 時間表記。上下キーで選択位置の値を増減します。</span>
            <div class="spinner">
              <button type="button" aria-label="時刻を増やす" :disabled="!ready || saving" @click="adjustTime(1)">
                <span class="triangle up" aria-hidden="true"></span>
              </button>
              <button type="button" aria-label="時刻を減らす" :disabled="!ready || saving" @click="adjustTime(-1)">
                <span class="triangle down" aria-hidden="true"></span>
              </button>
            </div>
          </div>
        </section>
      </div>

      <p v-if="error" class="error" role="alert">{{ error }}</p>
      <footer>
        <button type="button" class="settings" @click="openSettings">カレンダーの設定の変更</button>
        <div class="actions">
          <button type="submit" class="primary" :disabled="!ready || saving">OK</button>
          <button type="button" :disabled="saving" @click="closeDialog">キャンセル</button>
        </div>
      </footer>
    </form>
  </main>
</template>
