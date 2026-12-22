import type { Phase, ProblemKind } from './backend';
import type { Text } from './i18n';

/** Texts of the main window. `{host}` is the name of the computer. */
export const words = {
  choose: {
    title: [
      'Где работает Claude Code?',
      'Where does Claude Code run?',
      'Claude Code қайда жұмыс істейді?',
    ],
    found: [
      'Нашли компьютеры, к которым вы уже подключались.',
      'We found computers you have connected to before.',
      'Бұрын қосылған компьютерлеріңізді таптық.',
    ],
    none: [
      'Введите имя или адрес, с которым вы к нему подключаетесь.',
      'Enter the name or address you use to connect to it.',
      'Оған қосылатын атауды немесе мекенжайды енгізіңіз.',
    ],
    other: ['Другой компьютер', 'Another computer', 'Басқа компьютер'],
    address: ['Имя или адрес', 'Name or address', 'Атауы немесе мекенжайы'],
    details: [
      'Это то, что вы пишете после команды ssh: имя из ~/.ssh/config или user@address. Сам файл мы только читаем.',
      'This is what you type after the ssh command: a name from ~/.ssh/config or user@address. We only read that file.',
      'Бұл ssh командасынан кейін жазатыныңыз: ~/.ssh/config ішіндегі атау немесе user@address. Файлды тек оқимыз.',
    ],
    wrong: [
      'Такое имя не подойдёт. Проверьте, нет ли в нём пробелов.',
      'This name will not work. Check it for spaces.',
      'Бұл атау жарамайды. Бос орын жоқ па, тексеріңіз.',
    ],
  },
  buttons: {
    connect: ['Подключиться', 'Connect', 'Қосылу'],
    cancel: ['Отмена', 'Cancel', 'Бас тарту'],
    change: ['Сменить компьютер', 'Change computer', 'Компьютерді ауыстыру'],
    on: ['Включить', 'Turn on', 'Қосу'],
    off: ['Выключить', 'Turn off', 'Өшіру'],
    retry: ['Проверить снова', 'Check again', 'Қайта тексеру'],
    terminal: ['Открыть терминал', 'Open terminal', 'Терминалды ашу'],
    settings: ['Открыть настройки', 'Open settings', 'Баптауларды ашу'],
    here: ['Говорить отсюда', 'Speak from here', 'Осы жерден сөйлеу'],
    test: ['Проверить', 'Test', 'Тексеру'],
    stop: ['Хватит', 'Stop', 'Тоқтату'],
    remove: [
      'Удалить Micferry с {host}',
      'Remove Micferry from {host}',
      'Micferry-ді {host} ішінен жою',
    ],
    really: ['Точно удалить', 'Yes, remove', 'Иә, жою'],
  },
  phase: {
    off: {
      title: ['Micferry выключен', 'Micferry is off', 'Micferry өшірулі'],
      text: [
        'Claude не слышит вас, пока вы не включите связь с {host}.',
        'Claude cannot hear you until you turn on the link to {host}.',
        '{host} байланысын қоспайынша, Claude сізді естімейді.',
      ],
    },
    connecting: {
      title: ['Подключаемся к {host}', 'Connecting to {host}', '{host} байланысуда'],
      text: [
        'Обычно это занимает несколько секунд.',
        'It usually takes a few seconds.',
        'Әдетте бірнеше секунд алады.',
      ],
    },
    installing: {
      title: ['Готовим {host}', 'Setting up {host}', '{host} дайындалуда'],
      text: [
        'Ставим туда небольшого помощника. Это нужно один раз.',
        'We are putting a small helper there. This happens once.',
        'Оған шағын көмекші орнатамыз. Бұл бір рет қажет.',
      ],
    },
    ready: {
      title: ['Можно говорить', 'Ready for your voice', 'Сөйлеуге болады'],
      text: [
        'Откройте Claude Code на {host} этой командой и введите /voice tap. Дальше пробел начинает и заканчивает фразу.',
        'Open Claude Code on {host} with this command and type /voice tap. Then Space starts and ends a phrase.',
        '{host} ішінде Claude Code-ты осы командамен ашып, /voice tap енгізіңіз. Әрі қарай бос орын пернесі сөйлемді бастап, аяқтайды.',
      ],
    },
    recording: {
      title: ['Claude слушает', 'Claude is listening', 'Claude тыңдап тұр'],
      text: [
        'Говорите. Микрофон выключится сам, когда вы закончите фразу.',
        'Speak. The microphone turns off by itself when you finish.',
        'Сөйлеңіз. Аяқтаған соң микрофон өзі өшеді.',
      ],
    },
    retrying: {
      title: [
        'Восстанавливаем связь',
        'Restoring the connection',
        'Байланысты қалпына келтірудеміз',
      ],
      text: [
        '{host} пока не отвечает. Пробуем снова сами, Claude Code перезапускать не нужно.',
        '{host} does not answer yet. We keep trying, and Claude Code needs no restart.',
        '{host} әзірге жауап бермейді. Өзіміз қайталап көреміз, Claude Code-ты қайта іске қосу қажет емес.',
      ],
    },
  } satisfies Record<Exclude<Phase, 'problem'>, { title: Text; text: Text }>,
  problem: {
    badAddress: {
      title: ['Адрес {host} не найден', 'There is no address {host}', '{host} мекенжайы табылмады'],
      text: [
        'Проверьте, нет ли опечатки, и что интернет работает.',
        'Check it for typos, and that the internet works.',
        'Қатесі жоқ па және интернет жұмыс істей ме, тексеріңіз.',
      ],
    },
    unreachable: {
      title: ['{host} не отвечает', '{host} does not answer', '{host} жауап бермейді'],
      text: [
        'Скорее всего, он выключен, спит или находится в другой сети.',
        'It is probably off, asleep or on another network.',
        'Ол өшірулі, ұйқы режимінде немесе басқа желіде болуы мүмкін.',
      ],
    },
    denied: {
      title: ['{host} вас не узнал', '{host} did not recognize you', '{host} сізді танымады'],
      text: [
        'Откройте терминал: возможно, нужно ввести пароль от ключа. Если {host} каждый раз просит пароль, вход по ключу ещё не настроен.',
        'Open the terminal: your key may need its passphrase. If {host} asks for a password every time, login with a key is not set up yet.',
        'Терминалды ашыңыз: кілттің құпиясөзі керек болуы мүмкін. {host} әр жолы құпиясөз сұраса, кілтпен кіру әлі бапталмаған.',
      ],
    },
    hostKeyChanged: {
      title: ['{host} не похож на себя', '{host} does not look the same', '{host} бұрынғыдай емес'],
      text: [
        'Если систему на нём переустановили, это нормально. Если нет, спросите его владельца: кто-то может подменять компьютер.',
        'That is fine if its system was reinstalled. If not, ask its owner: someone may be impersonating it.',
        'Жүйесі қайта орнатылған болса, бұл қалыпты. Олай болмаса, иесінен сұраңыз: біреу оның атын жамылуы мүмкін.',
      ],
    },
    hostKeyUnknown: {
      title: [
        'Мы видим {host} впервые',
        'We see {host} for the first time',
        '{host} бізге алғаш кездесті',
      ],
      text: [
        'Терминал спросит, доверяете ли вы этому компьютеру. Если он ваш, ответьте yes.',
        'The terminal will ask whether you trust this computer. If it is yours, answer yes.',
        'Терминал бұл компьютерге сенетініңізді сұрайды. Ол сіздікі болса, yes деп жауап беріңіз.',
      ],
    },
    notLinux: {
      title: [
        'Мы попали в Windows, а не в Linux',
        'We reached Windows, not Linux',
        'Linux-қа емес, Windows-қа қосылдық',
      ],
      text: [
        'Claude Code работает в Linux внутри него, и подключаться нужно туда.',
        'Claude Code runs in Linux inside it, and that is where to connect.',
        'Claude Code оның ішіндегі Linux-та жұмыс істейді, соған қосылу керек.',
      ],
    },
    noSsh: {
      title: [
        'Не хватает программы для связи',
        'A connection program is missing',
        'Байланыс бағдарламасы жетіспейді',
      ],
      text: [
        'В настройках Windows откройте «Дополнительные компоненты» и добавьте «Клиент OpenSSH».',
        'In Windows settings open “Optional features” and add “OpenSSH Client”.',
        'Windows баптауларында «Қосымша құрамдастарды» ашып, «OpenSSH клиентін» қосыңыз.',
      ],
    },
    lost: {
      title: ['Связь с {host} прервалась', 'The link to {host} broke', '{host} байланысы үзілді'],
      text: ['Попробуйте ещё раз.', 'Try again.', 'Қайталап көріңіз.'],
    },
    replaced: {
      title: [
        'Работает микрофон другого устройства',
        'Another device is in use',
        'Басқа құрылғының микрофоны істеп тұр',
      ],
      text: [
        'К {host} подключился другой ваш компьютер, поэтому этот отключился.',
        'Another computer of yours connected to {host}, so this one was turned off.',
        '{host} компьютеріне басқа құрылғыңыз қосылды, сондықтан бұл ажыратылды.',
      ],
    },
    missingPackages: {
      title: [
        'Установим звук на {host}',
        'Install sound on {host}',
        '{host} ішіне дыбыс орнатамыз',
      ],
      text: [
        'Откроется терминал и спросит пароль от {host}. Это разрешение на установку, нам он не виден.',
        'A terminal will open and ask for the {host} password. That allows the installation; we do not see it.',
        'Терминал ашылып, {host} құпиясөзін сұрайды. Бұл орнатуға рұқсат, біз оны көрмейміз.',
      ],
    },
    agent: {
      title: [
        'Не получилось подготовить {host}',
        '{host} could not be set up',
        '{host} дайындау мүмкін болмады',
      ],
      text: [
        'Причина ниже, в разделе «Подробнее».',
        'The reason is below, under “Details”.',
        'Себебі төменде, «Толығырақ» бөлімінде.',
      ],
    },
  } satisfies Record<ProblemKind, { title: Text; text: Text }>,
  mic: {
    label: ['Микрофон', 'Microphone', 'Микрофон'],
    system: ['Как в системе: {name}', 'Same as the system: {name}', 'Жүйедегідей: {name}'],
    systemPlain: ['Как в системе', 'Same as the system', 'Жүйедегідей'],
    gone: ['{name} (не подключён)', '{name} (not connected)', '{name} (қосылмаған)'],
    silent: {
      title: ['Мы ничего не слышим', 'We cannot hear anything', 'Ештеңе естілмейді'],
      text: [
        'Разрешите Micferry слушать микрофон в настройках системы. Если разрешение есть, проверьте, не выключен ли микрофон, или выберите другой.',
        'Allow Micferry to use the microphone in the system settings. If it is allowed, check that the microphone is not muted, or choose another one.',
        'Жүйе баптауларында Micferry-ге микрофонды тыңдауға рұқсат беріңіз. Рұқсат болса, микрофон өшірулі емес пе, тексеріңіз немесе басқасын таңдаңыз.',
      ],
    },
    testing: {
      title: ['Скажите что-нибудь', 'Say something', 'Бірдеңе айтыңыз'],
      text: [
        'Если вода поднимается от голоса, микрофон работает. Звук никуда не уходит.',
        'If your voice lifts the water, the microphone works. The sound goes nowhere.',
        'Су дауысыңыздан көтерілсе, микрофон жұмыс істейді. Дыбыс ешқайда кетпейді.',
      ],
    },
    always: [
      'Не выключать микрофон между фразами',
      'Keep the microphone on between phrases',
      'Сөйлемдер арасында микрофонды өшірмеу',
    ],
    alwaysNote: [
      'Включите, если теряется начало фразы.',
      'Turn this on if the start of a phrase gets lost.',
      'Сөйлемнің басы жоғалса, қосыңыз.',
    ],
  },
  command: [
    'Команда для Claude Code на {host}',
    'Command for Claude Code on {host}',
    '{host} ішіндегі Claude Code командасы',
  ],
  willRun: ['Что выполнится', 'What will run', 'Не орындалады'],
  language: ['Язык', 'Language', 'Тіл'],
  more: ['Настройки', 'Settings', 'Баптаулар'],
  stays: {
    mac: [
      'Окно можно закрыть: Micferry останется в строке меню.',
      'You can close the window: Micferry stays in the menu bar.',
      'Терезені жабуға болады: Micferry мәзір жолағында қалады.',
    ],
    windows: [
      'Окно можно закрыть: Micferry останется возле часов.',
      'You can close the window: Micferry stays near the clock.',
      'Терезені жабуға болады: Micferry сағат жанында қалады.',
    ],
  },
  terminalFailed: [
    'Не удалось открыть терминал. Откройте его сами и выполните: ssh {host}',
    'The terminal could not be opened. Open it yourself and run: ssh {host}',
    'Терминалды ашу мүмкін болмады. Оны өзіңіз ашып, орындаңыз: ssh {host}',
  ],
} as const;

/** Problems that are solved by answering a question in a terminal. */
export const inTerminal: ProblemKind[] = ['denied', 'hostKeyUnknown', 'missingPackages'];
