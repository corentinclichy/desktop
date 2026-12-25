# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Почта
calendar-side-calendar = Календарь
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Календарь, { $n } приглашение без ответа
        [few] Календарь, { $n } приглашения без ответа
        [many] Календарь, { $n } приглашений без ответа
       *[other] Календарь, { $n } приглашения без ответа
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Все пространства
calendar-month-before = Предыдущий месяц
calendar-month-after = Следующий месяц
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Скрытые календари отображаются как «Занято».
# Opens Settings › Calendar.
calendar-add = Добавить календарь

## The page

calendar-new-event = Новое событие
calendar-today = Сегодня
# For screen readers: the choice of Day, Week or Month.
calendar-span = Показанные дни
calendar-day = День
calendar-week = Неделя
calendar-month = Месяц
calendar-day-before = Предыдущий день
calendar-day-after = Следующий день
calendar-week-before = Предыдущая неделя
calendar-week-after = Следующая неделя
calendar-week-number = Неделя { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Нет событий
        [one] { $n } событие
        [few] { $n } события
        [many] { $n } событий
       *[other] { $n } события
    }
# Events or guests there is no room for.
calendar-more = Ещё { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Занято
calendar-untitled = Без названия
calendar-not-answered = Без ответа

## Connecting an account

calendar-connect-title = Ваш календарь рядом с почтой
calendar-connect-detail = Подключите календари, которые у вас уже есть. Nimbra обращается к ним напрямую, а события остаются на этом компьютере и в вашем аккаунте.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Подключить { $service }
calendar-connecting = Завершите вход в { $service } в браузере.
calendar-connect-failed = Не удалось войти в { $service }. Попробуйте снова.
calendar-connect-sample = Это пример календаря. Откройте Nimbra со своей почтой, чтобы подключить собственный.
calendar-cancel = Отменить
calendar-try-again = Повторить
calendar-trouble-signed-out = Вход в этот календарь не выполнен. Войдите снова, чтобы увидеть новое.
calendar-trouble-offline = Нет подключения к сети. Показана последняя загруженная версия календаря.
calendar-trouble-busy = Сервис попросил Nimbra снизить скорость. Календарь обновится через несколько минут.
calendar-trouble-no-client = Эта версия Nimbra пока не может войти в этот календарь.
calendar-trouble-other = Не удалось прочитать этот календарь. Показана его последняя загруженная версия.

## An event

calendar-close = Закрыть
calendar-edit = Изменить
calendar-delete = Удалить
calendar-going = Вы будете?
calendar-yes = Да
calendar-maybe = Возможно
calendar-no = Нет
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Каждый раз
calendar-this-time = Только в этот раз
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Ответить в { $service }
# A guest who has not answered.
calendar-waiting = Без ответа
calendar-organizer = Организатор
calendar-people =
    { $n ->
        [one] { $n } участник
        [few] { $n } участника
        [many] { $n } участников
       *[other] { $n } участника
    }
calendar-count-yes = да: { $n }
calendar-count-waiting = без ответа: { $n }
calendar-starts-in =
    { $n ->
        [0] Начинается сейчас
       *[other] Начнётся через { $n } мин
    }
calendar-under-way = Уже идёт
calendar-join = Присоединиться
calendar-reminder-start = Напоминание в момент начала
calendar-reminder-minutes =
    { $n ->
        [one] Напоминание за { $n } минуту
        [few] Напоминание за { $n } минуты
        [many] Напоминание за { $n } минут
       *[other] Напоминание за { $n } минуты
    }
calendar-reminder-hours =
    { $n ->
        [one] Напоминание за { $n } час
        [few] Напоминание за { $n } часа
        [many] Напоминание за { $n } часов
       *[other] Напоминание за { $n } часа
    }
calendar-reminder-days =
    { $n ->
        [one] Напоминание за { $n } день
        [few] Напоминание за { $n } дня
        [many] Напоминание за { $n } дней
       *[other] Напоминание за { $n } дня
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Просьба перенести на { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = В это время вы свободны
calendar-busy-then = В это время вы заняты
# Which times of a repeating event to delete.
calendar-delete-which = Какие удалить?
calendar-delete-this = Только это
calendar-delete-all = Все

## An invitation in an email

calendar-on-your-calendar = В вашем календаре
calendar-show-the-day = Показать день
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = В календаре аккаунта { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Из этого письма неясно, о какой дате идёт речь. Ответьте в своём календаре.

## The form

calendar-edit-event = Изменить событие
calendar-title = Название
calendar-start = Начало
calendar-end = Конец
calendar-calendar = Календарь
calendar-invite-people = Пригласить людей
calendar-remove-guest = Удалить: { $name }
calendar-nobody-by-that-name = Чтобы пригласить кого-то нового, введите адрес полностью.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Сначала выберите, кого вы имеете в виду.
calendar-place = Место или ссылка
calendar-add-video = Добавить ссылку на видеозвонок
calendar-notes = Заметки
calendar-repeat = Повтор
calendar-repeat-never = Не повторяется
calendar-repeat-daily = Каждый день
calendar-repeat-weekdays = По будням
calendar-repeat-weekly = Каждую неделю
calendar-repeat-monthly = Каждый месяц
calendar-repeat-yearly = Каждый год
# How long an event is, beside its end.
calendar-minutes = { $n } мин
calendar-hours = { $n } ч
calendar-hours-minutes = { $hours } ч { $minutes } мин
calendar-guests-get-email = Участники получат письмо, на которое можно ответить.
calendar-gets-cancellation = { $name } получит письмо об отмене.
calendar-get-cancellations =
    { $n ->
        [one] { $n } участник получит письмо об отмене.
        [few] { $n } участника получат письмо об отмене.
        [many] { $n } участников получат письмо об отмене.
       *[other] { $n } участника получат письмо об отмене.
    }
calendar-all-get-cancellation = Участники получат письмо об отмене.
calendar-save = Сохранить
calendar-send-update = Отправить обновление
calendar-invite-one = Пригласить: { $name }
calendar-invite-many =
    { $n ->
        [one] Пригласить { $n } человека
        [few] Пригласить { $n } человек
        [many] Пригласить { $n } человек
       *[other] Пригласить { $n } человека
    }
calendar-none-writable = Ни в один из ваших календарей нельзя добавить событие.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Да, и перенести другую
calendar-say-yes-and-move = Принять и перенести «{ $title }»
calendar-say-yes-and-ask = Принять и попросить перенести «{ $title }»
calendar-suggest-another-time = Предложить другое время ({ $name })
calendar-ask-title = Попросить перенести «{ $title }» ({ $name })
calendar-move-title = Перенести «{ $title }»
calendar-next-free-times = Ближайшее свободное время с учётом всех календарей
calendar-pick-room-for-both = Выберите время, чтобы успеть на обе встречи.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } получит письмо с просьбой перенести на { $time }.
calendar-nobody-told = Других участников нет, поэтому никто не получит уведомления.
calendar-guests-told =
    { $n ->
        [one] { $n } участник узнает о новом времени.
        [few] { $n } участника узнают о новом времени.
        [many] { $n } участников узнают о новом времени.
       *[other] { $n } участника узнают о новом времени.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } получит ваше «да».
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = «{ $title }»: новое время { $time }.
calendar-not-moved = Событие «{ $title }» не перенесено.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } получит обновление.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Изменения к отправке
calendar-free = Свободно
calendar-plan-first = Сначала отправьте или отмените изменения в календаре.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Конфликт с «{ $title }»
calendar-move-other = Перенести другую
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Получит обновление календаря
# Under that: an email to them too.
calendar-add-message = Добавить сообщение
calendar-gets-yes = Получит ваше «да»
calendar-plan-drop = Отказаться
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = вместо { $time }
# Beside it: another one is picked.
calendar-change-time = Изменить
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Нажмите на новое время: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Не отправлять
calendar-gets-nothing = { $name } ничего не получит
calendar-untold = Сообщите сами: { $name }. Встреча останется на своём месте, пока { $name } её не перенесёт.
calendar-write-to = Написать: { $name }
calendar-finish-untold = Завершить без письма
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Принять без письма
calendar-send = Отправить
calendar-move = Перенести
calendar-yes-and-move = Принять и перенести
calendar-ask-to = Кому: { $address }
calendar-ask-from = От: { $address }
calendar-improve = Улучшить
calendar-improving = Улучшение…
calendar-writing-like-me = Пишется в вашем стиле…
calendar-help-cut = Ответ оборвался, не закончившись. Ваше письмо осталось без изменений.
calendar-ask-failed = Не удалось составить письмо. Ничего не отправлено.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = В письме не указано время { $time }.
calendar-no-free-time = Рядом с этой датой нет свободного времени.
calendar-not-all-read = Не удалось прочитать все ваши календари за этот день.

# The email itself, signed with the user's name.
calendar-ask-subject = Можно перенести «{ $title }»?
calendar-ask-hello = Здравствуйте, { $name }!
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = У меня накладка в это время ({ $day }, { $time }).
calendar-ask-offer = Можем перенести нашу встречу на другое время ({ $day }, { $time })?
calendar-ask-offer-same-day = Можем перенести нашу встречу на { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Можем перенести нашу встречу ({ $from }, { $was }) на другое время ({ $day }, { $time })?
calendar-ask-move-same-day = Можем перенести нашу встречу ({ $day }, { $was }) на { $time }?
calendar-ask-thanks = Заранее спасибо,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Переношу нашу встречу ({ $from }, { $was }) на новое время ({ $day }, { $time }).
calendar-tell-moved-same-day = Переношу нашу встречу ({ $day }, { $was }) на { $time }.

## The Undo pill, and what went wrong

calendar-added = Добавлено: { $title }
calendar-saved = Сохранено: { $title }
calendar-moved = Перенесено: { $title }
calendar-deleted = Удалено: { $title }
calendar-invited-one = Приглашение отправлено: { $name }
calendar-invited-many =
    { $n ->
        [one] Приглашён { $n } человек
        [few] Приглашены { $n } человека
        [many] Приглашено { $n } человек
       *[other] Приглашено { $n } человека
    }
calendar-answered = Ответ отправлен
calendar-said-yes = { $name } получит ваше «да»
calendar-said-maybe = { $name } получит ваше «возможно»
calendar-said-no = { $name } получит ваше «нет»
calendar-asked = Просьба о переносе: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Ваше «да» тоже не отправлено.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Ваше «да» не отправлено: ответьте на приглашение, когда то письмо будет отправлено.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra завершила работу раньше, чем календарь получил ваше последнее изменение в «{ $title }». Проверьте это событие.
calendar-left-many =
    { $n ->
        [one] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } событии. Проверьте их.
        [few] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } событиях. Проверьте их.
        [many] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } событиях. Проверьте их.
       *[other] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } события. Проверьте их.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Событие «{ $title }» ещё не сохранено.
calendar-open-again = Открыть снова
calendar-change-gone = Этого события больше нет в календаре.
calendar-change-outdated = Тем временем это событие изменилось. Посмотрите на него ещё раз, а затем внесите своё изменение.
calendar-change-refused = Этот календарь не позволяет вам это изменить.
calendar-change-offline = Нет подключения к сети: календарь не изменён.
calendar-change-failed = Календарь не принял изменение. Попробуйте снова.
# The answer never came back.
calendar-change-unsure = Календарь не подтвердил, что принял изменение. Он загружается заново.
calendar-change-signed-out = Вход не выполнен: календарь не изменён. Сначала войдите снова.
calendar-change-busy = Календарь пока не принимает новые изменения. Попробуйте снова через несколько минут.
calendar-disconnect-failed = Аккаунта больше нет в Nimbra, но удалить все его сохранённые данные не удалось.

## Settings › Calendar

settings-calendar-accounts = Подключённые календари
settings-calendar-count =
    { $n ->
        [one] { $n } календарь
        [few] { $n } календаря
        [many] { $n } календарей
       *[other] { $n } календаря
    }
settings-calendar-remove = Удалить
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra забудет этот аккаунт. Ваши события останутся в { $service }.
settings-calendar-connect = Подключить календарь
settings-calendar-connect-button = Подключить
settings-calendar-google = Google Календарь
settings-calendar-google-detail = Аккаунт Gmail или Google Workspace
settings-calendar-microsoft = Microsoft 365 и Outlook
settings-calendar-microsoft-detail = Рабочий, учебный или личный аккаунт Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Аккаунт Zoho Mail или Zoho Workplace
settings-calendar-space = Пространство каждого аккаунта
settings-calendar-space-detail = Его события видны в этом пространстве. В остальных они отображаются только как «Занято».
settings-calendar-notify = Уведомлять перед встречами
settings-calendar-notify-detail = Во время напоминания, заданного в событии, а если его нет, за 10 минут до начала.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = клавиша страницы календаря

## The sample calendar's calendars

calendar-sample-team = Команда
calendar-sample-launches = Запуски
calendar-sample-studio = Студия
calendar-sample-personal = Личное
calendar-sample-holidays = Праздники

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Новый календарь
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Новый календарь…
calendar-delete-calendar-menu = Удалить…
# For screen readers: what that menu is about.
calendar-menu-a11y = Календарь
calendar-new-calendar-name = Название календаря
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = В аккаунте { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Подключить другой аккаунт…
calendar-name-too-long = { $service } допускает не более { $n } символов.
calendar-delete-calendar-title = Удалить календарь «{ $name }»?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Он будет удалён из аккаунта { $account } ({ $service }) со всеми событиями, навсегда и для всех, кому он доступен.
calendar-delete-calendar = Удалить календарь
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Календарь «{ $name }» добавлен
calendar-list-deleted = Календарь «{ $name }» удалён
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Календарь «{ $name }» не добавлен.
calendar-not-deleted = Календарь «{ $name }» не удалён.
calendar-name-taken = В этом аккаунте уже есть календарь с таким названием.
calendar-not-allowed = { $service } этого не позволяет.
# The notice's button is “Sign in again”.
calendar-allow-again = Войдите в { $service } снова, чтобы разрешить это, и повторите попытку.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Ваши календари
settings-calendar-main = Основной календарь аккаунта: его нельзя удалить.
settings-calendar-not-yours = Удалить его может только владелец.
