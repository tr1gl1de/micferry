import type { AskKind, Fault, Phase, ProblemKind } from './backend';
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
    login: ['Войти', 'Log in', 'Кіру'],
    next: ['Продолжить', 'Continue', 'Жалғастыру'],
    trust: ['Да, это он', 'Yes, that is it', 'Иә, сол'],
    install: ['Установить', 'Install', 'Орнату'],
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
        'Войдите один раз с паролем от {host}. Дальше Micferry будет подключаться сам.',
        'Log in once with your {host} password. After that Micferry connects by itself.',
        '{host} құпиясөзімен бір рет кіріңіз. Әрі қарай Micferry өзі қосылады.',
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
        'Перед первым подключением нужно убедиться, что это действительно он.',
        'Before the first connection we need to make sure that it is the right one.',
        'Алғаш қосылмас бұрын, бұл шынымен сол екеніне көз жеткізу керек.',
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
        'Введите пароль, с которым вы входите в {host}. Micferry всё поставит сам, пароль не сохраняется.',
        'Enter the password you use on {host}. Micferry installs everything itself and does not keep the password.',
        '{host} ішіне кіретін құпиясөзді енгізіңіз. Micferry бәрін өзі орнатады, құпиясөз сақталмайды.',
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
  ask: {
    newServer: {
      title: ['Это ваш {host}?', 'Is this your {host}?', 'Бұл сіздің {host} ме?'],
      text: [
        'Если вы подключаетесь к своему компьютеру дома, смело продолжайте. Для чужого сервера сверьте отпечаток с его владельцем.',
        'If this is your own computer at home, go ahead. For somebody else’s server compare the fingerprint with its owner.',
        'Бұл үйдегі өз компьютеріңіз болса, жалғастыра беріңіз. Бөтен сервер болса, саусақ ізін иесімен салыстырыңыз.',
      ],
    },
    passphrase: {
      title: ['Введите пароль от ключа', 'Enter your key passphrase', 'Кілт құпиясөзін енгізіңіз'],
      text: [
        'Ваш ключ для {host} защищён паролем. Он нужен один раз и не сохраняется.',
        'Your key for {host} has a passphrase. It is needed once and is not kept.',
        '{host} кілтіңіз құпиясөзбен қорғалған. Ол бір рет керек, сақталмайды.',
      ],
    },
    password: {
      title: [
        'Введите пароль от {host}',
        'Enter your {host} password',
        '{host} құпиясөзін енгізіңіз',
      ],
      text: [
        'Тот, с которым вы входите на этот компьютер. Он нужен один раз и не сохраняется.',
        'The one you use to log in to that computer. It is needed once and is not kept.',
        'Сол компьютерге кіретін құпиясөзіңіз. Ол бір рет керек, сақталмайды.',
      ],
    },
    other: {
      title: ['{host} спрашивает', '{host} is asking', '{host} сұрап тұр'],
      text: [
        'Ответьте на вопрос этого компьютера.',
        'Answer the question of that computer.',
        'Сол компьютердің сұрағына жауап беріңіз.',
      ],
    },
  } satisfies Record<AskKind, { title: Text; text: Text }>,
  busy: {
    login: {
      title: ['Входим на {host}', 'Logging in to {host}', '{host} ішіне кіріп жатырмыз'],
      text: ['Это займёт несколько секунд.', 'This takes a few seconds.', 'Бірнеше секунд алады.'],
    },
    install: {
      title: ['Устанавливаем звук', 'Installing sound', 'Дыбыс орнатылуда'],
      text: [
        'Обычно хватает минуты. Окно можно свернуть.',
        'A minute is usually enough. You can minimize the window.',
        'Әдетте бір минут жеткілікті. Терезені жинап қоюға болады.',
      ],
    },
  },
  password: ['Пароль', 'Password', 'Құпиясөз'],
  answer: ['Ответ', 'Answer', 'Жауап'],
  fingerprint: ['Отпечаток', 'Fingerprint', 'Саусақ ізі'],
  ownKey: [
    'Чтобы больше не спрашивать пароль, Micferry добавит на {host} свой отдельный ключ. Ваши ключи и настройки SSH не меняются. Ключ удалится вместе с Micferry.',
    'To avoid asking again, Micferry adds its own separate key on {host}. Your keys and SSH settings stay as they are. The key is removed together with Micferry.',
    'Құпиясөзді қайта сұрамау үшін Micferry {host} ішіне өзінің бөлек кілтін қосады. Сіздің кілттеріңіз бен SSH баптауларыңыз өзгермейді. Кілт Micferry-мен бірге жойылады.',
  ],
  fault: {
    denied: [
      '{host} не принял вход. Возможно, он не разрешает входить по паролю.',
      '{host} refused the login. It may not allow passwords at all.',
      '{host} кіруге рұқсат бермеді. Ол құпиясөзбен кіруге мүлде рұқсат бермеуі мүмкін.',
    ],
    notLinux: [
      'Это Windows, а не Linux внутри него.',
      'This is Windows, not the Linux inside it.',
      'Бұл Windows, оның ішіндегі Linux емес.',
    ],
    connect: [
      'Связь прервалась. Попробуйте ещё раз.',
      'The connection broke. Try again.',
      'Байланыс үзілді. Қайталап көріңіз.',
    ],
    wrongPassword: [
      'Пароль не подошёл. Попробуйте ещё раз.',
      'The password is wrong. Try again.',
      'Құпиясөз қате. Қайталап көріңіз.',
    ],
    notAdmin: [
      'С вашим именем на {host} нельзя ставить программы. Попросите его владельца выполнить команду ниже.',
      'You may not install programs on {host}. Ask its owner to run the command below.',
      '{host} ішінде бағдарлама орнатуға құқығыңыз жоқ. Төмендегі команданы иесінен орындауын сұраңыз.',
    ],
    failed: [
      'Установка не удалась: {detail}',
      'The installation failed: {detail}',
      'Орнату сәтсіз аяқталды: {detail}',
    ],
    local: ['Не получилось: {detail}', 'It did not work: {detail}', 'Болмады: {detail}'],
  } satisfies Record<Fault['kind'], Text>,
} as const;

/** Problems that are solved by logging in once. */
export const needsLogin: ProblemKind[] = ['denied', 'hostKeyUnknown'];
