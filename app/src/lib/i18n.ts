export const languages = ['ru', 'en', 'kk'] as const;
export type Lang = (typeof languages)[number];

/** The same text in Russian, English and Kazakh. */
export type Text = readonly [ru: string, en: string, kk: string];

export const say = (text: Text, lang: Lang): string => text[languages.indexOf(lang)];

/** Names, commands and codes that are the same in every language. */
export const same = (value: string): Text => [value, value, value];

export const ui = {
  back: ['Назад', 'Back', 'Артқа'],
  details: ['Подробнее', 'Details', 'Толығырақ'],
  copy: ['Скопировать', 'Copy', 'Көшіру'],
  copied: ['Скопировано', 'Copied', 'Көшірілді'],
  step: ['Шаг {n} из {m}', 'Step {n} of {m}', '{m} қадамның {n}-қадамы'],
  status: {
    ok: ['Готово', 'Done', 'Дайын'],
    todo: ['Будет сделано', 'To do', 'Жасалады'],
    work: ['Выполняется', 'In progress', 'Орындалып жатыр'],
    wait: ['Ожидает', 'Waiting', 'Кезекте'],
    bad: ['Нужно исправить', 'Needs fixing', 'Түзету керек'],
  },
  mic: {
    off: ['Выключено', 'Off', 'Өшірулі'],
    connecting: ['Подключение', 'Connecting', 'Қосылуда'],
    ready: ['Слышу вас', 'I can hear you', 'Сізді естіп тұрмын'],
    recording: ['Claude слушает', 'Claude is listening', 'Claude тыңдап тұр'],
    done: ['Всё работает', 'Everything works', 'Бәрі жұмыс істейді'],
    error: ['Нет звука', 'No sound', 'Дыбыс жоқ'],
  },
} satisfies Record<string, Text | Record<string, Text>>;
