import { same, type Text } from './i18n';

export type Status = 'ok' | 'todo' | 'work' | 'wait' | 'bad';
export type MicState = 'off' | 'connecting' | 'ready' | 'recording' | 'done' | 'error';

export type Block =
  | {
      kind: 'choice';
      label: Text;
      options: { title: Text; note?: Text; to?: string; flow?: string }[];
    }
  | { kind: 'checks'; items: { label: Text; note?: Text; status: Status }[]; running?: boolean }
  | { kind: 'steps'; items: Text[] }
  | { kind: 'code'; label: Text; value: string }
  | {
      kind: 'input';
      label: Text;
      placeholder: string;
      value?: string;
      error?: Text;
      long?: boolean;
    }
  | { kind: 'select'; label: Text; options: Text[]; note?: Text }
  | { kind: 'note'; text: Text }
  | { kind: 'mic'; state: MicState; quiet?: boolean };

export interface Screen {
  /** Which step of the wizard it belongs to. */
  stage: Stage;
  /** Name in the list of the mock-up. */
  name: Text;
  mood: 'normal' | 'loading' | 'error' | 'success';
  title: Text;
  text: Text;
  blocks?: Block[];
  details?: Text;
  /** Without `to` the button leads where the selected option says. */
  primary?: { label: Text; to?: string };
  secondary?: { label: Text; to: string; flow?: string };
  /** Where the screen goes by itself when the work is done. */
  auto?: string;
}

export type Stage = 'where' | 'prepare' | 'pair' | 'connect' | 'server' | 'test';

const next: Text = ['Продолжить', 'Continue', 'Жалғастыру'];
const retry: Text = ['Проверить снова', 'Check again', 'Қайта тексеру'];
const openTerminal: Text = ['Открыть терминал', 'Open terminal', 'Терминалды ашу'];
const cancel: Text = ['Отмена', 'Cancel', 'Бас тарту'];
const otherWay: Text = ['Другой способ', 'Another way', 'Басқа тәсіл'];

/** Languages that `/voice` understands; the system language comes first. */
const speech: Block = {
  kind: 'select',
  label: ['На каком языке вы говорите', 'The language you speak', 'Қай тілде сөйлейсіз'],
  options: [
    'Русский',
    'English',
    'Čeština',
    'Dansk',
    'Deutsch',
    'Ελληνικά',
    'Español',
    'Français',
    'हिन्दी',
    'Bahasa Indonesia',
    'Italiano',
    '日本語',
    '한국어',
    'Nederlands',
    'Norsk',
    'Polski',
    'Português',
    'Svenska',
    'Türkçe',
    'Українська',
  ].map(same),
  note: [
    'Claude будет и отвечать на этом языке. Казахскую речь он пока не распознаёт.',
    'Claude will answer in this language too.',
    'Claude осы тілде жауап береді. Қазақша сөйлеуді ол әзірге танымайды.',
  ],
};

const wsl: Text = ['Linux внутри Windows', 'Linux inside Windows', 'Windows ішіндегі Linux'];
const sound: Text = ['Передача звука', 'Sound support', 'Дыбыс жеткізу'];
const claude: Text = same('Claude Code');
const settings: Text = [
  'Голосовой ввод в Claude Code',
  'Voice input in Claude Code',
  'Claude Code-та дауыспен енгізу',
];

const pairingCode = 'MF1-7Q4K-RT2N-9WXA-EXAMPLE-ONLY';
const replyCode = 'MF1R-C8VD-3HJM-P6YE-EXAMPLE-ONLY';

export const screens = {
  where: {
    stage: 'where',
    name: ['Где говорить', 'Where to speak', 'Қайда сөйлеу'],
    mood: 'normal',
    title: ['Где вы будете говорить?', 'Where will you speak?', 'Қай жерде сөйлейсіз?'],
    text: [
      'Claude Code работает на этом компьютере. Выберите, где ваш микрофон.',
      'Claude Code runs on this computer. Choose where your microphone is.',
      'Claude Code осы компьютерде жұмыс істейді. Микрофон қайда екенін таңдаңыз.',
    ],
    blocks: [
      {
        kind: 'choice',
        label: ['Где микрофон', 'Where the microphone is', 'Микрофон қайда'],
        options: [
          {
            title: ['На этом компьютере', 'On this computer', 'Осы компьютерде'],
            note: [
              'Микрофон подключён сюда',
              'The microphone is connected here',
              'Микрофон осында қосылған',
            ],
            to: 'prepare',
            flow: 'here',
          },
          {
            title: ['На другом компьютере', 'On another computer', 'Басқа компьютерде'],
            note: [
              'Например, на ноутбуке в той же сети',
              'For example, a laptop on the same network',
              'Мысалы, сол желідегі ноутбукте',
            ],
            to: 'prepare',
            flow: 'other',
          },
        ],
      },
    ],
    primary: { label: next },
    secondary: {
      label: ['Claude Code на сервере', 'Claude Code is on a server', 'Claude Code серверде'],
      to: 'connect',
      flow: 'away',
    },
  },

  prepare: {
    stage: 'prepare',
    name: ['План', 'Plan', 'Жоспар'],
    mood: 'normal',
    title: ['Подготовим компьютер', 'Let’s prepare the computer', 'Компьютерді дайындайық'],
    text: [
      'Проверили, что уже есть. Остальное сделаем за вас.',
      'We checked what is already here. We will do the rest.',
      'Не бар екенін тексердік. Қалғанын өзіміз жасаймыз.',
    ],
    blocks: [
      {
        kind: 'checks',
        items: [
          { label: same('Windows 11'), status: 'ok' },
          { label: wsl, status: 'todo' },
          { label: claude, status: 'todo' },
          { label: sound, status: 'todo' },
          { label: settings, status: 'todo' },
        ],
      },
      speech,
    ],
    details: [
      'Установим WSL 2 с Ubuntu, пакеты pulseaudio и libasound2-plugins, Claude Code. Windows один раз попросит разрешение администратора. Прежние настройки Claude Code сохраним.',
      'We will install WSL 2 with Ubuntu, the pulseaudio and libasound2-plugins packages, and Claude Code. Windows will ask for administrator permission once. Your old Claude Code settings will be kept.',
      'Ubuntu бар WSL 2, pulseaudio мен libasound2-plugins пакеттерін және Claude Code орнатамыз. Windows әкімші рұқсатын бір рет сұрайды. Claude Code-тың бұрынғы баптаулары сақталады.',
    ],
    primary: { label: ['Настроить', 'Set up', 'Баптау'], to: 'prepare-working' },
  },
  'prepare-working': {
    stage: 'prepare',
    name: ['Установка', 'Installing', 'Орнату'],
    mood: 'loading',
    title: ['Готовим компьютер', 'Preparing the computer', 'Компьютер дайындалуда'],
    text: [
      'Это займёт несколько минут. Можно заниматься своими делами.',
      'This takes a few minutes. You can do something else meanwhile.',
      'Бұл бірнеше минут алады. Өз шаруаңызбен айналыса беріңіз.',
    ],
    blocks: [
      {
        kind: 'checks',
        running: true,
        items: [
          { label: same('Windows 11'), status: 'ok' },
          { label: wsl, status: 'work' },
          { label: claude, status: 'wait' },
          { label: sound, status: 'wait' },
          { label: settings, status: 'wait' },
        ],
      },
    ],
    auto: 'prepare-restart',
  },
  'prepare-restart': {
    stage: 'prepare',
    name: ['Перезагрузка', 'Restart', 'Қайта қосу'],
    mood: 'normal',
    title: [
      'Нужно перезагрузить компьютер',
      'The computer needs a restart',
      'Компьютерді қайта қосу керек',
    ],
    text: [
      'Сохраните открытые файлы. После перезагрузки мы продолжим с этого места.',
      'Save your open files. After the restart we will continue from here.',
      'Ашық файлдарды сақтаңыз. Қайта қосылған соң осы жерден жалғастырамыз.',
    ],
    blocks: [{ kind: 'mic', state: 'off', quiet: true }],
    primary: { label: ['Перезагрузить', 'Restart now', 'Қайта қосу'], to: 'prepare-user' },
    secondary: { label: ['Позже', 'Later', 'Кейінірек'], to: 'prepare' },
  },
  'prepare-user': {
    stage: 'prepare',
    name: ['Имя и пароль', 'Name and password', 'Аты мен құпиясөз'],
    mood: 'normal',
    title: [
      'Придумайте имя и пароль',
      'Choose a name and a password',
      'Атау мен құпиясөз ойлап табыңыз',
    ],
    text: [
      'Они нужны для Linux. Введите их в окне терминала, мы их не увидим.',
      'Linux needs them. Type them in the terminal window; we will not see them.',
      'Олар Linux үшін керек. Терминал терезесіне енгізіңіз, біз оларды көрмейміз.',
    ],
    blocks: [
      {
        kind: 'steps',
        items: [
          [
            'Имя: латинскими буквами, без пробелов.',
            'Name: Latin letters, no spaces.',
            'Атауы: латын әріптерімен, бос орынсыз.',
          ],
          [
            'Пароль: при вводе буквы не видны, так и должно быть.',
            'Password: nothing appears while you type, and that is fine.',
            'Құпиясөз: тергенде әріптер көрінбейді, солай болуы керек.',
          ],
          [
            'Запомните пароль: он понадобится для установки программ.',
            'Remember the password: you will need it to install programs.',
            'Құпиясөзді есте сақтаңыз: ол бағдарлама орнатуға керек болады.',
          ],
        ],
      },
    ],
    primary: { label: openTerminal, to: 'prepare-done' },
  },
  'prepare-done': {
    stage: 'prepare',
    name: ['Готово', 'Done', 'Дайын'],
    mood: 'success',
    title: ['Компьютер готов', 'The computer is ready', 'Компьютер дайын'],
    text: [
      'Осталось войти в Claude Code, если вы ещё не вошли. Нужен аккаунт Claude.ai, а не API-ключ.',
      'Sign in to Claude Code if you have not yet. You need a Claude.ai account, not an API key.',
      'Claude Code-қа әлі кірмесеңіз, кіріңіз. API кілті емес, Claude.ai аккаунты керек.',
    ],
    blocks: [
      {
        kind: 'checks',
        items: [
          { label: wsl, status: 'ok' },
          { label: claude, status: 'ok' },
          { label: sound, status: 'ok' },
          { label: settings, status: 'ok' },
        ],
      },
    ],
    primary: { label: next, to: '@next' },
  },
  'prepare-bios': {
    stage: 'prepare',
    name: ['Виртуализация выключена', 'Virtualization is off', 'Виртуалдандыру өшірулі'],
    mood: 'error',
    title: ['Включите виртуализацию', 'Turn on virtualization', 'Виртуалдандыруды қосыңыз'],
    text: [
      'Без неё Linux не запустится. Она включается в настройках самого компьютера.',
      'Linux cannot start without it. It is turned on in the computer’s own setup.',
      'Онсыз Linux іске қосылмайды. Ол компьютердің өз баптауларында қосылады.',
    ],
    blocks: [
      {
        kind: 'steps',
        items: [
          [
            'Сфотографируйте этот экран: дальше он не будет виден.',
            'Take a photo of this screen: you will not see it later.',
            'Осы экранды суретке түсіріңіз: кейін ол көрінбейді.',
          ],
          [
            'Перезагрузите компьютер и сразу нажимайте Del или F2.',
            'Restart and keep pressing Del or F2 right away.',
            'Компьютерді қайта қосып, бірден Del немесе F2 басыңыз.',
          ],
          [
            'Найдите Virtualization, VT-x или SVM и выберите Enabled.',
            'Find Virtualization, VT-x or SVM and choose Enabled.',
            'Virtualization, VT-x немесе SVM тауып, Enabled таңдаңыз.',
          ],
          [
            'Нажмите F10, чтобы сохранить и выйти.',
            'Press F10 to save and exit.',
            'Сақтап шығу үшін F10 басыңыз.',
          ],
        ],
      },
    ],
    primary: { label: retry, to: 'prepare' },
  },
  'prepare-old': {
    stage: 'prepare',
    name: ['Старая версия Linux', 'Old Linux version', 'Linux ескі нұсқасы'],
    mood: 'normal',
    title: ['Обновить Linux?', 'Update Linux?', 'Linux жаңартылсын ба?'],
    text: [
      'Сейчас стоит старая версия, в ней нет звука. Файлы останутся на месте.',
      'The old version is installed, and it has no sound. Your files will stay.',
      'Қазір ескі нұсқа тұр, онда дыбыс жоқ. Файлдарыңыз орнында қалады.',
    ],
    blocks: [
      {
        kind: 'note',
        text: [
          'Обновление может занять до часа. Открытые программы Linux закроются. На всякий случай сохраните копию важных файлов.',
          'The update can take up to an hour. Open Linux programs will close. Make a copy of important files, just in case.',
          'Жаңарту бір сағатқа дейін созылуы мүмкін. Ашық Linux бағдарламалары жабылады. Маңызды файлдардың көшірмесін сақтап қойыңыз.',
        ],
      },
    ],
    details: [
      'Ubuntu перейдёт с WSL 1 на WSL 2: wsl --set-version Ubuntu 2',
      'Ubuntu will move from WSL 1 to WSL 2: wsl --set-version Ubuntu 2',
      'Ubuntu WSL 1-ден WSL 2-ге көшеді: wsl --set-version Ubuntu 2',
    ],
    primary: { label: ['Обновить', 'Update', 'Жаңарту'], to: 'prepare-working' },
    secondary: { label: cancel, to: 'where' },
  },
  'prepare-many': {
    stage: 'prepare',
    name: ['Несколько Linux', 'Several Linux systems', 'Бірнеше Linux'],
    mood: 'normal',
    title: [
      'Где работает Claude Code?',
      'Where does Claude Code run?',
      'Claude Code қайда жұмыс істейді?',
    ],
    text: [
      'На компьютере несколько систем Linux. Выберите одну.',
      'There are several Linux systems on this computer. Choose one.',
      'Компьютерде бірнеше Linux жүйесі бар. Біреуін таңдаңыз.',
    ],
    blocks: [
      {
        kind: 'choice',
        label: ['Система', 'System', 'Жүйе'],
        options: [
          {
            title: same('Ubuntu 24.04'),
            note: [
              'Claude Code уже здесь',
              'Claude Code is already here',
              'Claude Code осында бар',
            ],
          },
          { title: same('Debian') },
        ],
      },
    ],
    primary: { label: next, to: 'prepare' },
  },
  'prepare-failed': {
    stage: 'prepare',
    name: ['Нет интернета', 'No internet', 'Интернет жоқ'],
    mood: 'error',
    title: ['Не удалось скачать Linux', 'Could not download Linux', 'Linux жүктелмеді'],
    text: [
      'Похоже, пропал интернет. Проверьте его и продолжите: готовое не пропадёт.',
      'The internet seems to be down. Check it and continue: finished steps are kept.',
      'Интернет үзілген сияқты. Тексеріп, жалғастырыңыз: дайын қадамдар сақталады.',
    ],
    blocks: [
      {
        kind: 'checks',
        items: [
          { label: same('Windows 11'), status: 'ok' },
          { label: wsl, status: 'bad' },
          { label: claude, status: 'wait' },
          { label: sound, status: 'wait' },
          { label: settings, status: 'wait' },
        ],
      },
    ],
    details: [
      'wsl --install завершилась с ошибкой: сервер не найден.',
      'wsl --install failed: the server name could not be resolved.',
      'wsl --install қатемен аяқталды: сервер табылмады.',
    ],
    primary: { label: next, to: 'prepare-working' },
  },

  pair: {
    stage: 'pair',
    name: ['Разрешение', 'Permission', 'Рұқсат'],
    mood: 'normal',
    title: [
      'Свяжем два компьютера',
      'Let’s link the two computers',
      'Екі компьютерді байланыстырайық',
    ],
    text: [
      'Разрешим подключаться сюда из вашей домашней сети. Из интернета доступа не будет.',
      'We will allow connections from your home network. Nobody can connect from the internet.',
      'Үй желісінен осында қосылуға рұқсат береміз. Интернеттен қол жеткізілмейді.',
    ],
    blocks: [
      {
        kind: 'checks',
        items: [
          {
            label: [
              'Разрешить вход только вашему устройству',
              'Let only your device in',
              'Тек сіздің құрылғыңызға рұқсат беру',
            ],
            status: 'todo',
          },
          {
            label: [
              'Открыть доступ в домашней сети',
              'Open access in the home network',
              'Үй желісінде қолжетімді ету',
            ],
            status: 'todo',
          },
          {
            label: ['Перезапустить Linux', 'Restart Linux', 'Linux-ты қайта қосу'],
            note: [
              'Открытые в нём программы закроются',
              'Programs open in it will close',
              'Онда ашық бағдарламалар жабылады',
            ],
            status: 'todo',
          },
        ],
      },
    ],
    details: [
      'SSH-сервер в Ubuntu, вход только по ключу, порт 2222. Правило брандмауэра Windows: только частная сеть, только этот порт.',
      'An SSH server in Ubuntu, key-only login, port 2222. Windows firewall rule: private network only, this port only.',
      'Ubuntu ішіндегі SSH сервері, тек кілтпен кіру, 2222 порты. Windows брандмауэрінің ережесі: тек жеке желі, тек осы порт.',
    ],
    primary: { label: ['Разрешить', 'Allow', 'Рұқсат беру'], to: 'pair-code' },
  },
  'pair-code': {
    stage: 'pair',
    name: ['Обмен кодами', 'Exchange codes', 'Код алмасу'],
    mood: 'normal',
    title: ['Обменяйтесь кодами', 'Exchange codes', 'Код алмасыңыз'],
    text: [
      'Установите Micferry на втором компьютере и вставьте там этот код. Паролей в нём нет.',
      'Install Micferry on the other computer and paste this code there. It holds no passwords.',
      'Екінші компьютерге Micferry орнатып, осы кодты сонда қойыңыз. Онда құпиясөз жоқ.',
    ],
    blocks: [
      {
        kind: 'code',
        label: ['Код этого компьютера', 'This computer’s code', 'Осы компьютердің коды'],
        value: pairingCode,
      },
      {
        kind: 'input',
        label: [
          'Код со второго компьютера',
          'Code from the other computer',
          'Екінші компьютердегі код',
        ],
        placeholder: 'MF1R-…',
        value: replyCode,
        long: true,
      },
    ],
    primary: { label: next, to: 'pair-confirm' },
  },
  'pair-bad': {
    stage: 'pair',
    name: ['Код не подошёл', 'Wrong code', 'Код сәйкес емес'],
    mood: 'error',
    title: ['Этот код не подходит', 'This code does not fit', 'Бұл код сәйкес келмейді'],
    text: [
      'Скопируйте его на втором компьютере ещё раз, целиком.',
      'Copy it on the other computer again, all of it.',
      'Оны екінші компьютерден толығымен қайта көшіріңіз.',
    ],
    blocks: [
      {
        kind: 'code',
        label: ['Код этого компьютера', 'This computer’s code', 'Осы компьютердің коды'],
        value: pairingCode,
      },
      {
        kind: 'input',
        label: [
          'Код со второго компьютера',
          'Code from the other computer',
          'Екінші компьютердегі код',
        ],
        placeholder: 'MF1R-…',
        value: 'MF1R-C8VD-3H',
        error: ['Код обрывается', 'The code is cut off', 'Код толық емес'],
        long: true,
      },
    ],
    primary: { label: next, to: 'pair-confirm' },
  },
  'pair-confirm': {
    stage: 'pair',
    name: ['Подтверждение', 'Confirmation', 'Растау'],
    mood: 'normal',
    title: ['Это ваш MacBook Air?', 'Is this your MacBook Air?', 'Бұл сіздің MacBook Air ме?'],
    text: [
      'Он сможет подключаться к Linux на этом компьютере. Чужое устройство не разрешайте.',
      'It will be able to connect to Linux on this computer. Do not allow a stranger’s device.',
      'Ол осы компьютердегі Linux-қа қосыла алады. Бөтен құрылғыға рұқсат бермеңіз.',
    ],
    blocks: [{ kind: 'mic', state: 'connecting', quiet: true }],
    details: [
      'Ключ ED25519, отпечаток SHA256:пример-отпечатка',
      'ED25519 key, fingerprint SHA256:example-fingerprint',
      'ED25519 кілті, саусақ ізі SHA256:мысал',
    ],
    primary: { label: ['Да, это мой', 'Yes, it is mine', 'Иә, менікі'], to: 'pair-done' },
    secondary: { label: ['Не разрешать', 'Do not allow', 'Рұқсат бермеу'], to: 'pair-code' },
  },
  'pair-done': {
    stage: 'pair',
    name: ['Связаны', 'Linked', 'Байланысты'],
    mood: 'success',
    title: ['Компьютеры связаны', 'The computers are linked', 'Компьютерлер байланысты'],
    text: [
      'Продолжайте на MacBook Air. Этот компьютер должен быть включён, когда вы говорите с Claude.',
      'Continue on the MacBook Air. Keep this computer on while you talk to Claude.',
      'MacBook Air-да жалғастырыңыз. Claude-пен сөйлескенде бұл компьютер қосулы тұрсын.',
    ],
    blocks: [{ kind: 'mic', state: 'done', quiet: true }],
    primary: { label: ['Закрыть', 'Close', 'Жабу'], to: 'where' },
  },

  connect: {
    stage: 'connect',
    name: ['Выбор компьютера', 'Choose a computer', 'Компьютер таңдау'],
    mood: 'normal',
    title: [
      'Где работает Claude Code?',
      'Where does Claude Code run?',
      'Claude Code қайда жұмыс істейді?',
    ],
    text: [
      'Нашли компьютеры, к которым вы уже подключались.',
      'We found computers that you have connected to before.',
      'Бұрын қосылған компьютерлеріңізді таптық.',
    ],
    blocks: [
      {
        kind: 'choice',
        label: ['Компьютер', 'Computer', 'Компьютер'],
        options: [
          { title: same('home-pc'), to: 'connecting' },
          { title: same('work-server'), to: 'connecting' },
          {
            title: ['У меня есть код', 'I have a code', 'Менде код бар'],
            note: [
              'Его показывает Micferry на другом компьютере',
              'Micferry shows it on the other computer',
              'Оны басқа компьютердегі Micferry көрсетеді',
            ],
            to: 'code',
          },
          {
            title: ['Ввести адрес', 'Enter an address', 'Мекенжай енгізу'],
            to: 'manual',
          },
        ],
      },
    ],
    details: [
      'Список взят из ~/.ssh/config. Файл мы не меняем, подключаемся командой ssh home-pc.',
      'The list comes from ~/.ssh/config. We never change it and connect with ssh home-pc.',
      'Тізім ~/.ssh/config файлынан алынды. Оны өзгертпейміз, ssh home-pc командасымен қосыламыз.',
    ],
    primary: { label: next },
  },
  'connect-empty': {
    stage: 'connect',
    name: ['Первое подключение', 'First connection', 'Алғашқы қосылу'],
    mood: 'normal',
    title: [
      'Где работает Claude Code?',
      'Where does Claude Code run?',
      'Claude Code қайда жұмыс істейді?',
    ],
    text: [
      'Проще всего с кодом: его покажет Micferry на том компьютере.',
      'A code is the easiest way: Micferry shows it on that computer.',
      'Кодпен қосылған оңай: оны сол компьютердегі Micferry көрсетеді.',
    ],
    blocks: [
      {
        kind: 'choice',
        label: ['Способ', 'Way', 'Тәсіл'],
        options: [
          {
            title: [
              'На моём компьютере с Windows',
              'On my Windows computer',
              'Менің Windows компьютерімде',
            ],
            note: ['Подключимся по коду', 'We will connect with a code', 'Код арқылы қосыламыз'],
            to: 'code',
          },
          {
            title: ['На сервере', 'On a server', 'Серверде'],
            note: [
              'Понадобятся адрес и имя пользователя',
              'You will need its address and a user name',
              'Мекенжай мен пайдаланушы аты керек',
            ],
            to: 'manual',
          },
        ],
      },
    ],
    primary: { label: next },
  },
  code: {
    stage: 'connect',
    name: ['Вставить код', 'Paste the code', 'Код қою'],
    mood: 'normal',
    title: ['Вставьте код', 'Paste the code', 'Кодты қойыңыз'],
    text: [
      'Откройте Micferry на компьютере с Claude Code и скопируйте код оттуда.',
      'Open Micferry on the computer with Claude Code and copy the code from there.',
      'Claude Code тұрған компьютерде Micferry ашып, кодты көшіріп алыңыз.',
    ],
    blocks: [
      {
        kind: 'input',
        label: ['Код подключения', 'Connection code', 'Қосылу коды'],
        placeholder: 'MF1-…',
        value: pairingCode,
        long: true,
      },
    ],
    primary: { label: next, to: 'code-reply' },
    secondary: { label: otherWay, to: 'connect' },
  },
  'code-reply': {
    stage: 'connect',
    name: ['Ответный код', 'Reply code', 'Жауап коды'],
    mood: 'normal',
    title: ['Отправьте ответный код', 'Send the reply code', 'Жауап кодын жіберіңіз'],
    text: [
      'Вставьте его в Micferry на том компьютере и подтвердите подключение.',
      'Paste it into Micferry on that computer and confirm the connection.',
      'Оны сол компьютердегі Micferry-ге қойып, қосылуды растаңыз.',
    ],
    blocks: [
      {
        kind: 'code',
        label: ['Ответный код', 'Reply code', 'Жауап коды'],
        value: replyCode,
      },
      {
        kind: 'note',
        text: [
          'Код не секретный: его можно отправить себе в любом мессенджере.',
          'The code is not a secret: you can send it to yourself in any messenger.',
          'Код құпия емес: оны өзіңізге кез келген мессенджерде жібере аласыз.',
        ],
      },
    ],
    details: [
      'Внутри открытый SSH-ключ, созданный только для Micferry. Закрытый остаётся на этом компьютере.',
      'It holds a public SSH key made only for Micferry. The private key stays on this computer.',
      'Ішінде тек Micferry үшін жасалған ашық SSH кілті бар. Жабық кілт осы компьютерде қалады.',
    ],
    primary: { label: ['Код вставлен', 'I have pasted it', 'Код қойылды'], to: 'connecting' },
  },
  manual: {
    stage: 'connect',
    name: ['Адрес сервера', 'Server address', 'Сервер мекенжайы'],
    mood: 'normal',
    title: ['Введите адрес сервера', 'Enter the server address', 'Сервер мекенжайын енгізіңіз'],
    text: [
      'Его и имя пользователя выдаёт тот, кто настраивал сервер.',
      'Whoever set up the server gives you both the address and the user name.',
      'Мекенжай мен пайдаланушы атын серверді баптаған адам береді.',
    ],
    blocks: [
      {
        kind: 'input',
        label: ['Адрес', 'Address', 'Мекенжай'],
        placeholder: 'server.example.com',
        value: 'server.example.com',
      },
      {
        kind: 'input',
        label: ['Имя пользователя', 'User name', 'Пайдаланушы аты'],
        placeholder: 'anna',
        value: 'anna',
      },
    ],
    details: [
      'Порт: 22. Другой порт укажите после двоеточия: server.example.com:2222',
      'Port: 22. Write another one after a colon: server.example.com:2222',
      'Порт: 22. Басқа портты қос нүктеден кейін жазыңыз: server.example.com:2222',
    ],
    primary: { label: next, to: 'manual-trust' },
    secondary: { label: otherWay, to: 'connect' },
  },
  'manual-trust': {
    stage: 'connect',
    name: ['Первая встреча', 'First meeting', 'Алғашқы кездесу'],
    mood: 'normal',
    title: ['Это тот самый сервер?', 'Is this the right server?', 'Бұл сол сервер ме?'],
    text: [
      'Мы видим его впервые. Сверьте отпечаток с тем, что вам дал владелец сервера.',
      'We see it for the first time. Compare the fingerprint with the one from the server’s owner.',
      'Оны бірінші рет көріп тұрмыз. Саусақ ізін сервер иесі бергенімен салыстырыңыз.',
    ],
    blocks: [
      {
        kind: 'code',
        label: ['Отпечаток сервера', 'Server fingerprint', 'Сервердің саусақ ізі'],
        value: 'SHA256:EXAMPLE/fingerprint/of/the/server/0000000',
      },
    ],
    primary: { label: ['Да, совпадает', 'Yes, it matches', 'Иә, сәйкес'], to: 'manual-key' },
    secondary: { label: ['Не совпадает', 'It does not', 'Сәйкес емес'], to: 'manual' },
  },
  'manual-key': {
    stage: 'connect',
    name: ['Пароль от сервера', 'Server password', 'Сервер құпиясөзі'],
    mood: 'normal',
    title: ['Один раз введите пароль', 'Enter the password once', 'Құпиясөзді бір рет енгізіңіз'],
    text: [
      'Откроется терминал, сервер спросит пароль. Дальше Micferry будет входить без него.',
      'A terminal will open, and the server will ask for its password. After that Micferry logs in without it.',
      'Терминал ашылып, сервер құпиясөз сұрайды. Кейін Micferry онсыз кіреді.',
    ],
    blocks: [
      {
        kind: 'note',
        text: [
          'Пароль видит только сервер. Micferry его не узнаёт и не хранит.',
          'Only the server sees the password. Micferry never learns or stores it.',
          'Құпиясөзді тек сервер көреді. Micferry оны білмейді әрі сақтамайды.',
        ],
      },
    ],
    details: [
      'Создадим отдельный SSH-ключ и добавим его в ~/.ssh/authorized_keys на сервере. Ваши ключи не трогаем.',
      'We will create a separate SSH key and add it to ~/.ssh/authorized_keys on the server. Your own keys stay untouched.',
      'Бөлек SSH кілтін жасап, сервердегі ~/.ssh/authorized_keys файлына қосамыз. Өз кілттеріңізге тимейміз.',
    ],
    primary: { label: openTerminal, to: 'connecting' },
  },
  connecting: {
    stage: 'connect',
    name: ['Подключение', 'Connecting', 'Қосылу'],
    mood: 'loading',
    title: ['Подключаемся к home-pc', 'Connecting to home-pc', 'home-pc-ге қосыламыз'],
    text: [
      'Обычно это занимает несколько секунд.',
      'This usually takes a few seconds.',
      'Бұл әдетте бірнеше секунд алады.',
    ],
    blocks: [{ kind: 'mic', state: 'connecting' }],
    secondary: { label: cancel, to: 'connect' },
    auto: 'server',
  },
  'connect-login': {
    stage: 'connect',
    name: ['Нужен ваш ответ', 'Your answer is needed', 'Сіздің жауабыңыз керек'],
    mood: 'error',
    title: [
      'home-pc ждёт вашего ответа',
      'home-pc needs your answer',
      'home-pc жауабыңызды күтуде',
    ],
    text: [
      'Откройте терминал и ответьте на его вопрос. Возможно, он спросит пароль.',
      'Open the terminal and answer its question. It may ask for a password.',
      'Терминалды ашып, сұрағына жауап беріңіз. Құпиясөз сұрауы мүмкін.',
    ],
    blocks: [{ kind: 'mic', state: 'connecting', quiet: true }],
    details: [
      'Выполним ssh home-pc в видимом окне: нужен пароль от ключа или подтверждение нового сервера.',
      'We will run ssh home-pc in a visible window: a key passphrase or a new server has to be confirmed.',
      'ssh home-pc командасын көрінетін терезеде орындаймыз: кілт құпиясөзі немесе жаңа серверді растау керек.',
    ],
    primary: { label: openTerminal, to: 'connecting' },
  },
  'connect-address': {
    stage: 'connect',
    name: ['Неверный адрес', 'Wrong address', 'Қате мекенжай'],
    mood: 'error',
    title: ['Такого адреса нет', 'There is no such address', 'Мұндай мекенжай жоқ'],
    text: [
      'Проверьте, нет ли опечатки, и попробуйте ещё раз.',
      'Check it for typos and try again.',
      'Қатесі жоғын тексеріп, қайталап көріңіз.',
    ],
    blocks: [
      {
        kind: 'input',
        label: ['Адрес', 'Address', 'Мекенжай'],
        placeholder: 'server.example.com',
        value: 'sevrer.example.com',
        error: ['Адрес не найден', 'Address not found', 'Мекенжай табылмады'],
      },
    ],
    primary: { label: retry, to: 'connecting' },
  },
  'connect-offline': {
    stage: 'connect',
    name: ['Компьютер недоступен', 'Computer is offline', 'Компьютер қолжетімсіз'],
    mood: 'error',
    title: ['home-pc не отвечает', 'home-pc does not answer', 'home-pc жауап бермейді'],
    text: [
      'Скорее всего, он выключен, спит или находится в другой сети.',
      'It is probably off, asleep or on another network.',
      'Ол өшірулі, ұйқы режимінде немесе басқа желіде болуы мүмкін.',
    ],
    blocks: [
      {
        kind: 'steps',
        items: [
          [
            'Включите его и войдите в Windows.',
            'Turn it on and sign in to Windows.',
            'Оны қосып, Windows жүйесіне кіріңіз.',
          ],
          [
            'Откройте на нём Ubuntu: без этого она может спать.',
            'Open Ubuntu on it: it may be asleep otherwise.',
            'Онда Ubuntu ашыңыз: әйтпесе ол ұйықтап тұруы мүмкін.',
          ],
          [
            'Проверьте, что оба компьютера в одной сети.',
            'Make sure both computers are on the same network.',
            'Екі компьютер де бір желіде екенін тексеріңіз.',
          ],
        ],
      },
    ],
    primary: { label: retry, to: 'connecting' },
  },
  'connect-denied': {
    stage: 'connect',
    name: ['Вход отклонён', 'Login refused', 'Кіруге тыйым салынды'],
    mood: 'error',
    title: ['home-pc вас не узнал', 'home-pc did not recognize you', 'home-pc сізді танымады'],
    text: [
      'Попробуйте войти в терминале. Если там получится, проверьте снова.',
      'Try to log in from the terminal. If that works, check again.',
      'Терминал арқылы кіріп көріңіз. Кіре алсаңыз, қайта тексеріңіз.',
    ],
    blocks: [{ kind: 'mic', state: 'error', quiet: true }],
    details: [
      'Permission denied (publickey). Команда для проверки: ssh home-pc',
      'Permission denied (publickey). Command to check: ssh home-pc',
      'Permission denied (publickey). Тексеру командасы: ssh home-pc',
    ],
    primary: { label: openTerminal, to: 'connect-login' },
    secondary: { label: retry, to: 'connecting' },
  },
  'connect-windows': {
    stage: 'connect',
    name: ['Windows вместо Linux', 'Windows, not Linux', 'Linux емес, Windows'],
    mood: 'error',
    title: [
      'Мы попали в Windows, а не в Linux',
      'We reached Windows, not Linux',
      'Linux-қа емес, Windows-қа қосылдық',
    ],
    text: [
      'Claude Code работает в Linux внутри него. Откройте там Micferry и получите код.',
      'Claude Code runs in Linux inside it. Open Micferry there and get a code.',
      'Claude Code оның ішіндегі Linux-та жұмыс істейді. Сонда Micferry ашып, код алыңыз.',
    ],
    blocks: [{ kind: 'mic', state: 'error', quiet: true }],
    details: [
      'Ответил SSH-сервер Windows. У Ubuntu в WSL должен быть свой SSH-сервер на другом порту.',
      'The SSH server of Windows answered. Ubuntu in WSL needs its own SSH server on another port.',
      'Windows-тың SSH сервері жауап берді. WSL ішіндегі Ubuntu-ға басқа порттағы өз SSH сервері керек.',
    ],
    primary: { label: ['Ввести код', 'Enter a code', 'Код енгізу'], to: 'code' },
    secondary: { label: retry, to: 'connecting' },
  },
  'connect-changed': {
    stage: 'connect',
    name: ['Сервер изменился', 'Server has changed', 'Сервер өзгерген'],
    mood: 'error',
    title: [
      'home-pc не похож на себя',
      'home-pc does not look the same',
      'home-pc бұрынғыдай емес',
    ],
    text: [
      'Если систему на нём переустановили, это нормально. Если нет, кто-то может подменять его.',
      'That is fine if its system was reinstalled. If not, someone may be impersonating it.',
      'Жүйесі қайта орнатылған болса, бұл қалыпты. Олай болмаса, біреу оның атын жамылуы мүмкін.',
    ],
    blocks: [
      {
        kind: 'note',
        text: [
          'Мы остановили подключение. Спросите владельца компьютера, прежде чем продолжать.',
          'We have stopped the connection. Ask the computer’s owner before you go on.',
          'Қосылуды тоқтаттық. Жалғастырмас бұрын компьютер иесінен сұраңыз.',
        ],
      },
    ],
    details: [
      'Ключ сервера не совпадает с сохранённым в known_hosts. Сами мы этот файл не меняем.',
      'The server key differs from the one in known_hosts. We never change that file ourselves.',
      'Сервер кілті known_hosts ішіндегімен сәйкес емес. Бұл файлды өзіміз өзгертпейміз.',
    ],
    primary: { label: openTerminal, to: 'connect-login' },
    secondary: { label: cancel, to: 'connect' },
  },

  server: {
    stage: 'server',
    name: ['План', 'Plan', 'Жоспар'],
    mood: 'normal',
    title: ['Подготовим home-pc', 'Let’s prepare home-pc', 'home-pc дайындайық'],
    text: [
      'Подключились. Осталось добавить туда звук.',
      'Connected. Now let’s add sound there.',
      'Қосылдық. Енді оған дыбыс қосу қалды.',
    ],
    blocks: [
      {
        kind: 'checks',
        items: [
          { label: ['Подключение', 'Connection', 'Қосылым'], status: 'ok' },
          { label: claude, status: 'ok' },
          { label: sound, status: 'todo' },
          { label: settings, status: 'todo' },
        ],
      },
      speech,
    ],
    details: [
      'Ubuntu 24.04. Добавим команду claude-voice и папку ~/.local/share/micferry. Системный звук не изменится, прежние настройки Claude Code сохраним.',
      'Ubuntu 24.04. We will add the claude-voice command and the ~/.local/share/micferry folder. System sound stays as it is, and your old Claude Code settings will be kept.',
      'Ubuntu 24.04. claude-voice командасын және ~/.local/share/micferry қалтасын қосамыз. Жүйелік дыбыс өзгермейді, Claude Code-тың бұрынғы баптаулары сақталады.',
    ],
    primary: { label: ['Настроить', 'Set up', 'Баптау'], to: 'server-packages' },
  },
  'server-packages': {
    stage: 'server',
    name: ['Нужны программы', 'Programs needed', 'Бағдарламалар керек'],
    mood: 'normal',
    title: ['Установим звук на home-pc', 'Install sound on home-pc', 'home-pc-ге дыбыс орнатамыз'],
    text: [
      'Откроется терминал и спросит пароль от home-pc. Это разрешение на установку.',
      'A terminal will open and ask for the home-pc password. That allows the installation.',
      'Терминал ашылып, home-pc құпиясөзін сұрайды. Бұл орнатуға рұқсат.',
    ],
    blocks: [
      {
        kind: 'code',
        label: ['Что выполнится', 'What will run', 'Не орындалады'],
        value: 'sudo apt-get install --no-remove pulseaudio',
      },
    ],
    primary: { label: openTerminal, to: 'server-working' },
  },
  'server-working': {
    stage: 'server',
    name: ['Настройка', 'Setting up', 'Баптау'],
    mood: 'loading',
    title: ['Готовим home-pc', 'Preparing home-pc', 'home-pc дайындалуда'],
    text: ['Осталось меньше минуты.', 'This takes less than a minute.', 'Бір минутқа жетпейді.'],
    blocks: [
      {
        kind: 'checks',
        running: true,
        items: [
          { label: ['Подключение', 'Connection', 'Қосылым'], status: 'ok' },
          { label: claude, status: 'ok' },
          { label: sound, status: 'work' },
          { label: settings, status: 'wait' },
        ],
      },
    ],
    auto: 'test',
  },
  'server-claude': {
    stage: 'server',
    name: ['Нет Claude Code', 'No Claude Code', 'Claude Code жоқ'],
    mood: 'normal',
    title: ['Установить Claude Code?', 'Install Claude Code?', 'Claude Code орнатылсын ба?'],
    text: [
      'На home-pc его пока нет. После установки войдите в свой аккаунт Claude.ai.',
      'home-pc does not have it yet. After the installation, sign in to your Claude.ai account.',
      'home-pc-де ол әлі жоқ. Орнатқан соң Claude.ai аккаунтыңызға кіріңіз.',
    ],
    blocks: [
      {
        kind: 'note',
        text: [
          'Голос работает только с аккаунтом Claude.ai. API-ключ не подойдёт.',
          'Voice works only with a Claude.ai account. An API key will not do.',
          'Дауыс тек Claude.ai аккаунтымен жұмыс істейді. API кілті жарамайды.',
        ],
      },
    ],
    details: [
      'Официальный способ: curl -fsSL https://claude.ai/install.sh | bash',
      'The official way: curl -fsSL https://claude.ai/install.sh | bash',
      'Ресми тәсіл: curl -fsSL https://claude.ai/install.sh | bash',
    ],
    primary: { label: ['Установить', 'Install', 'Орнату'], to: 'server' },
  },
  'server-rights': {
    stage: 'server',
    name: ['Нет прав', 'No rights', 'Құқық жоқ'],
    mood: 'error',
    title: [
      'Нужна помощь администратора',
      'You need the administrator’s help',
      'Әкімші көмегі керек',
    ],
    text: [
      'Вам нельзя устанавливать программы на work-server. Отправьте эту команду его владельцу.',
      'You may not install programs on work-server. Send this command to its owner.',
      'work-server-ге бағдарлама орнатуға құқығыңыз жоқ. Осы команданы иесіне жіберіңіз.',
    ],
    blocks: [
      {
        kind: 'code',
        label: ['Команда', 'Command', 'Команда'],
        value: 'sudo apt-get install --no-remove pulseaudio',
      },
    ],
    primary: { label: retry, to: 'server' },
    secondary: {
      label: ['Другой компьютер', 'Another computer', 'Басқа компьютер'],
      to: 'connect',
    },
  },
  'server-system': {
    stage: 'server',
    name: ['Система не подходит', 'Unsupported system', 'Жүйе сәйкес емес'],
    mood: 'error',
    title: [
      'Fedora пока не поддерживается',
      'Fedora is not supported yet',
      'Fedora әзірге қолдау таппайды',
    ],
    text: [
      'Micferry работает с Ubuntu и Debian. На work-server мы ничего не изменили.',
      'Micferry works with Ubuntu and Debian. We have changed nothing on work-server.',
      'Micferry Ubuntu және Debian жүйелерімен жұмыс істейді. work-server-де ештеңе өзгертпедік.',
    ],
    blocks: [{ kind: 'mic', state: 'error', quiet: true }],
    primary: {
      label: ['Другой компьютер', 'Another computer', 'Басқа компьютер'],
      to: 'connect',
    },
  },

  test: {
    stage: 'test',
    name: ['Уровень звука', 'Sound level', 'Дыбыс деңгейі'],
    mood: 'normal',
    title: ['Скажите что-нибудь', 'Say something', 'Бірдеңе айтыңыз'],
    text: [
      'Если круг отзывается на голос, микрофон работает.',
      'If the circle answers to your voice, the microphone works.',
      'Шеңбер дауысыңызға жауап берсе, микрофон жұмыс істейді.',
    ],
    blocks: [
      { kind: 'mic', state: 'ready' },
      {
        kind: 'select',
        label: ['Микрофон', 'Microphone', 'Микрофон'],
        options: [
          ['Встроенный микрофон', 'Built-in microphone', 'Кірістірілген микрофон'],
          ['Наушники', 'Headphones', 'Құлаққап'],
        ],
      },
    ],
    primary: { label: ['Меня слышно', 'It hears me', 'Мені естіді'], to: 'test-claude' },
  },
  'test-permission': {
    stage: 'test',
    name: ['Нет доступа', 'No permission', 'Рұқсат жоқ'],
    mood: 'error',
    title: [
      'Разрешите доступ к микрофону',
      'Allow access to the microphone',
      'Микрофонға рұқсат беріңіз',
    ],
    text: [
      'Система не даёт Micferry слушать. Включите его в настройках и вернитесь сюда.',
      'The system does not let Micferry listen. Turn it on in the settings and come back.',
      'Жүйе Micferry-ге тыңдауға рұқсат бермейді. Баптаулардан қосып, осында оралыңыз.',
    ],
    blocks: [{ kind: 'mic', state: 'error' }],
    primary: {
      label: ['Открыть настройки', 'Open settings', 'Баптауларды ашу'],
      to: 'test',
    },
  },
  'test-silent': {
    stage: 'test',
    name: ['Тишина', 'Silence', 'Тыныштық'],
    mood: 'error',
    title: ['Мы ничего не слышим', 'We cannot hear anything', 'Ештеңе естілмейді'],
    text: [
      'Проверьте, не выключен ли микрофон, или выберите другой.',
      'Check that the microphone is not muted, or choose another one.',
      'Микрофон өшірулі емес пе, тексеріңіз немесе басқасын таңдаңыз.',
    ],
    blocks: [
      { kind: 'mic', state: 'error' },
      {
        kind: 'select',
        label: ['Микрофон', 'Microphone', 'Микрофон'],
        options: [
          ['Наушники', 'Headphones', 'Құлаққап'],
          ['Встроенный микрофон', 'Built-in microphone', 'Кірістірілген микрофон'],
        ],
      },
    ],
    primary: { label: retry, to: 'test' },
  },
  'test-claude': {
    stage: 'test',
    name: ['Проба с Claude', 'Try with Claude', 'Claude-пен сынау'],
    mood: 'normal',
    title: ['Теперь скажите это Claude', 'Now say it to Claude', 'Енді Claude-ке айтыңыз'],
    text: [
      'Откроем Claude Code. Когда он будет готов, сделайте так:',
      'We will open Claude Code. When it is ready, do this:',
      'Claude Code ашамыз. Дайын болғанда мынаны жасаңыз:',
    ],
    blocks: [
      {
        kind: 'steps',
        items: [
          ['Коротко нажмите пробел.', 'Press Space briefly.', 'Бос орын пернесін қысқа басыңыз.'],
          [
            'Скажите: «Привет, Claude, как дела?»',
            'Say: “Hello Claude, how are you?”',
            '«Привет, Claude, как дела?» деңіз.',
          ],
          ['Нажмите пробел ещё раз.', 'Press Space again.', 'Бос орынды тағы бір рет басыңыз.'],
        ],
      },
    ],
    details: [
      'Это режим tap: /voice tap. В режиме hold пробел нужно держать, пока говорите.',
      'This is the tap mode: /voice tap. In the hold mode, keep Space pressed while you speak.',
      'Бұл tap режимі: /voice tap. Hold режимінде сөйлегенде бос орынды басып тұру керек.',
    ],
    primary: {
      label: ['Открыть Claude Code', 'Open Claude Code', 'Claude Code ашу'],
      to: 'test-listening',
    },
  },
  'test-listening': {
    stage: 'test',
    name: ['Claude слушает', 'Claude listens', 'Claude тыңдауда'],
    mood: 'loading',
    title: ['Говорите', 'Speak', 'Сөйлеңіз'],
    text: [
      'Голос доходит до Claude. Закончив, нажмите пробел ещё раз.',
      'Your voice reaches Claude. Press Space again when you finish.',
      'Дауысыңыз Claude-ке жетіп тұр. Аяқтаған соң бос орынды қайта басыңыз.',
    ],
    blocks: [{ kind: 'mic', state: 'recording' }],
    auto: 'test-result',
  },
  'test-result': {
    stage: 'test',
    name: ['Результат', 'Result', 'Нәтиже'],
    mood: 'normal',
    title: ['Ваши слова появились?', 'Did your words appear?', 'Сөздеріңіз пайда болды ма?'],
    text: [
      'Посмотрите в окно Claude Code: там должен быть текст вашей фразы.',
      'Look at the Claude Code window: the text of your phrase should be there.',
      'Claude Code терезесіне қараңыз: онда айтқан сөзіңіздің мәтіні болуы керек.',
    ],
    blocks: [{ kind: 'mic', state: 'done', quiet: true }],
    primary: { label: ['Да, всё верно', 'Yes, all correct', 'Иә, бәрі дұрыс'], to: 'done' },
    secondary: { label: ['Нет', 'No', 'Жоқ'], to: 'test-failed' },
  },
  'test-failed': {
    stage: 'test',
    name: ['Не распознал', 'Not recognized', 'Танымады'],
    mood: 'error',
    title: ['Claude не записал фразу', 'Claude did not write it down', 'Claude сөзіңізді жазбады'],
    text: [
      'Мы проверили весь путь голоса и нашли, где он прервался.',
      'We checked the whole way of your voice and found the break.',
      'Дауыс жолын толық тексеріп, қай жерде үзілгенін таптық.',
    ],
    blocks: [
      {
        kind: 'checks',
        items: [
          { label: ['Микрофон', 'Microphone', 'Микрофон'], status: 'ok' },
          { label: ['Подключение', 'Connection', 'Қосылым'], status: 'ok' },
          { label: sound, status: 'ok' },
          {
            label: ['Вход в Claude Code', 'Claude Code sign-in', 'Claude Code-қа кіру'],
            note: ['Войдите через Claude.ai', 'Sign in with Claude.ai', 'Claude.ai арқылы кіріңіз'],
            status: 'bad',
          },
        ],
      },
    ],
    primary: {
      label: ['Открыть Claude Code', 'Open Claude Code', 'Claude Code ашу'],
      to: 'test-listening',
    },
    secondary: { label: retry, to: 'test-claude' },
  },
  done: {
    stage: 'test',
    name: ['Всё готово', 'All set', 'Бәрі дайын'],
    mood: 'success',
    title: ['Готово, можно говорить', 'All set, start talking', 'Дайын, сөйлей беріңіз'],
    text: [
      'Коротко нажмите пробел, говорите, нажмите ещё раз.',
      'Press Space briefly, speak, press it again.',
      'Бос орынды қысқа басып, сөйлеңіз де, қайта басыңыз.',
    ],
    blocks: [
      { kind: 'mic', state: 'done' },
      {
        kind: 'note',
        text: [
          'Micferry живёт рядом с часами. Микрофон включается, только когда Claude слушает.',
          'Micferry lives next to the clock. The microphone is on only while Claude listens.',
          'Micferry сағаттың жанында тұрады. Микрофон Claude тыңдағанда ғана қосылады.',
        ],
      },
    ],
    primary: {
      label: ['Открыть Claude Code', 'Open Claude Code', 'Claude Code ашу'],
      to: 'done',
    },
  },
} satisfies Record<string, Screen>;

export type ScreenId = keyof typeof screens;
export const screen = (id: ScreenId): Screen => screens[id];

export interface Flow {
  name: Text;
  system: 'mac' | 'windows';
  stages: Stage[];
}

export const flows = {
  mac: {
    name: [
      'Mac → Claude на другом компьютере',
      'Mac → Claude on another computer',
      'Mac → басқа компьютердегі Claude',
    ],
    system: 'mac',
    stages: ['connect', 'server', 'test'],
  },
  here: {
    name: ['Windows: говорю здесь', 'Windows: I speak here', 'Windows: осында сөйлеймін'],
    system: 'windows',
    stages: ['where', 'prepare', 'test'],
  },
  other: {
    name: [
      'Windows: говорю на другом',
      'Windows: I speak elsewhere',
      'Windows: басқа жерде сөйлеймін',
    ],
    system: 'windows',
    stages: ['where', 'prepare', 'pair'],
  },
  away: {
    name: [
      'Windows → Claude на сервере',
      'Windows → Claude on a server',
      'Windows → сервердегі Claude',
    ],
    system: 'windows',
    stages: ['connect', 'server', 'test'],
  },
} satisfies Record<string, Flow>;
export type FlowId = keyof typeof flows;

/** Screens of a path in the order of its steps. */
export const screensOf = (flow: FlowId): ScreenId[] =>
  (Object.keys(screens) as ScreenId[])
    .filter((id) => (flows[flow].stages as Stage[]).includes(screens[id].stage))
    .sort(
      (a, b) =>
        (flows[flow].stages as Stage[]).indexOf(screens[a].stage) -
        (flows[flow].stages as Stage[]).indexOf(screens[b].stage),
    );

/** Follows a link; `@next` means the first screen of the next step. */
export function follow(
  flow: FlowId,
  from: ScreenId,
  to: string,
  other?: string,
): { flow: FlowId; id: ScreenId } {
  if (other) return { flow: other as FlowId, id: to as ScreenId };
  if (to === '@next') {
    const stages: Stage[] = flows[flow].stages;
    const stage = stages[stages.indexOf(screens[from].stage) + 1] ?? stages[0];
    return { flow, id: stage };
  }
  const id = to as ScreenId;
  const fits = (f: FlowId) => (flows[f].stages as Stage[]).includes(screens[id].stage);
  return { flow: fits(flow) ? flow : (Object.keys(flows) as FlowId[]).find(fits)!, id };
}
