# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Poczta
calendar-side-calendar = Kalendarz
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalendarz, { $n } zaproszenie bez odpowiedzi
        [few] Kalendarz, { $n } zaproszenia bez odpowiedzi
        [many] Kalendarz, { $n } zaproszeń bez odpowiedzi
       *[other] Kalendarz, { $n } zaproszenia bez odpowiedzi
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Wszystkie przestrzenie
calendar-month-before = Poprzedni miesiąc
calendar-month-after = Następny miesiąc
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Ukryte kalendarze są widoczne jako „Zajęte”.
# Opens Settings › Calendar.
calendar-add = Dodaj kalendarz

## The page

calendar-new-event = Nowe wydarzenie
calendar-today = Dzisiaj
# For screen readers: the choice of Day, Week or Month.
calendar-span = Pokazywane dni
calendar-day = Dzień
calendar-week = Tydzień
calendar-month = Miesiąc
calendar-day-before = Poprzedni dzień
calendar-day-after = Następny dzień
calendar-week-before = Poprzedni tydzień
calendar-week-after = Następny tydzień
calendar-week-number = Tydzień { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Brak wydarzeń
        [one] { $n } wydarzenie
        [few] { $n } wydarzenia
        [many] { $n } wydarzeń
       *[other] { $n } wydarzenia
    }
# Events or guests there is no room for.
calendar-more = Jeszcze { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Zajęte
calendar-untitled = Bez tytułu
calendar-not-answered = Bez odpowiedzi

## Connecting an account

calendar-connect-title = Twój kalendarz obok poczty
calendar-connect-detail = Połącz kalendarze, które już masz. Nimbra komunikuje się z nimi bezpośrednio, a wydarzenia zostają na tym komputerze i na twoim koncie.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Połącz { $service }
calendar-connecting = Dokończ logowanie przez { $service } w przeglądarce.
calendar-connect-failed = Logowanie przez { $service } nie powiodło się. Spróbuj ponownie.
calendar-connect-sample = To jest przykładowy kalendarz. Otwórz Nimbrę z własną pocztą, aby połączyć swój.
calendar-cancel = Anuluj
calendar-try-again = Spróbuj ponownie
calendar-trouble-signed-out = Ten kalendarz jest wylogowany. Zaloguj się ponownie, aby zobaczyć, co nowego.
calendar-trouble-offline = Jesteś offline. Widzisz ostatnio pobraną wersję kalendarza.
calendar-trouble-busy = Usługa poprosiła Nimbrę, by zwolniła. Kalendarz zostanie odczytany ponownie za kilka minut.
calendar-trouble-no-client = Ta wersja Nimbry nie może jeszcze zalogować się do tego kalendarza.
calendar-trouble-other = Nie udało się odczytać tego kalendarza. Widzisz jego ostatnio pobraną wersję.

## An event

calendar-close = Zamknij
calendar-edit = Edytuj
calendar-delete = Usuń
calendar-going = Będziesz?
calendar-yes = Tak
calendar-maybe = Może
calendar-no = Nie
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Za każdym razem
calendar-this-time = Tylko tym razem
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Odpowiedz przez { $service }
# A guest who has not answered.
calendar-waiting = Bez odpowiedzi
calendar-organizer = Organizator
calendar-people =
    { $n ->
        [one] { $n } uczestnik
        [few] { $n } uczestników
        [many] { $n } uczestników
       *[other] { $n } uczestnika
    }
calendar-count-yes = tak: { $n }
calendar-count-waiting = bez odpowiedzi: { $n }
calendar-starts-in =
    { $n ->
        [0] Zaczyna się teraz
       *[other] Zaczyna się za { $n } min
    }
calendar-under-way = Trwa
calendar-join = Dołącz
calendar-reminder-start = Przypomnienie w chwili rozpoczęcia
calendar-reminder-minutes =
    { $n ->
        [one] Przypomnienie { $n } minutę wcześniej
        [few] Przypomnienie { $n } minuty wcześniej
        [many] Przypomnienie { $n } minut wcześniej
       *[other] Przypomnienie { $n } minuty wcześniej
    }
calendar-reminder-hours =
    { $n ->
        [one] Przypomnienie { $n } godzinę wcześniej
        [few] Przypomnienie { $n } godziny wcześniej
        [many] Przypomnienie { $n } godzin wcześniej
       *[other] Przypomnienie { $n } godziny wcześniej
    }
calendar-reminder-days =
    { $n ->
        [one] Przypomnienie { $n } dzień wcześniej
        [few] Przypomnienie { $n } dni wcześniej
        [many] Przypomnienie { $n } dni wcześniej
       *[other] Przypomnienie { $n } dnia wcześniej
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Prośba o przełożenie na { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Ten termin masz wolny
calendar-busy-then = Ten termin masz zajęty
# Which times of a repeating event to delete.
calendar-delete-which = Które usunąć?
calendar-delete-this = Tylko to
calendar-delete-all = Wszystkie

## An invitation in an email

calendar-on-your-calendar = W twoim kalendarzu
calendar-show-the-day = Pokaż dzień
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = W kalendarzu konta { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Z tego e-maila nie wynika, o który termin chodzi. Odpowiedz w kalendarzu.

## The form

calendar-edit-event = Edytuj wydarzenie
calendar-title = Tytuł
calendar-start = Początek
calendar-end = Koniec
calendar-calendar = Kalendarz
calendar-invite-people = Zaproś osoby
calendar-remove-guest = Usuń: { $name }
calendar-nobody-by-that-name = Aby zaprosić kogoś nowego, wpisz pełny adres.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Najpierw wybierz, o kogo chodzi.
calendar-place = Miejsce lub link
calendar-add-video = Dodaj link do wideorozmowy
calendar-notes = Notatki
calendar-repeat = Powtarzanie
calendar-repeat-never = Nie powtarza się
calendar-repeat-daily = Codziennie
calendar-repeat-weekdays = W dni robocze
calendar-repeat-weekly = Co tydzień
calendar-repeat-monthly = Co miesiąc
calendar-repeat-yearly = Co rok
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes } min
calendar-guests-get-email = Uczestnicy dostaną e-mail, na który mogą odpowiedzieć.
calendar-gets-cancellation = { $name } dostanie wiadomość o odwołaniu.
calendar-get-cancellations =
    { $n ->
        [one] { $n } uczestnik dostanie wiadomość o odwołaniu.
        [few] { $n } uczestników dostanie wiadomość o odwołaniu.
        [many] { $n } uczestników dostanie wiadomość o odwołaniu.
       *[other] { $n } uczestnika dostanie wiadomość o odwołaniu.
    }
calendar-all-get-cancellation = Uczestnicy dostaną wiadomość o odwołaniu.
calendar-save = Zapisz
calendar-send-update = Wyślij aktualizację
calendar-invite-one = Zaproś: { $name }
calendar-invite-many =
    { $n ->
        [one] Zaproś { $n } osobę
        [few] Zaproś { $n } osoby
        [many] Zaproś { $n } osób
       *[other] Zaproś { $n } osoby
    }
calendar-none-writable = Do żadnego z twoich kalendarzy nie można dodać wydarzenia.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Tak, i przełóż drugie
calendar-say-yes-and-move = Zaakceptuj i przełóż „{ $title }”
calendar-say-yes-and-ask = Zaakceptuj i poproś o przełożenie „{ $title }”
calendar-suggest-another-time = Zaproponuj inny termin ({ $name })
calendar-ask-title = Poproś o przełożenie „{ $title }” ({ $name })
calendar-move-title = Przełóż „{ $title }”
calendar-next-free-times = Najbliższe wolne terminy we wszystkich kalendarzach
calendar-pick-room-for-both = Wybierz termin, który pozwoli zdążyć na oba spotkania.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } dostanie e-mail z prośbą o termin { $time }.
calendar-nobody-told = Nie ma innych uczestników, więc nikt nie dostanie powiadomienia.
calendar-guests-told =
    { $n ->
        [one] { $n } uczestnik dowie się o nowym terminie.
        [few] { $n } uczestników dowie się o nowym terminie.
        [many] { $n } uczestników dowie się o nowym terminie.
       *[other] { $n } uczestnika dowie się o nowym terminie.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } dostanie twoje „tak”.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = „{ $title }”: nowy termin { $time }.
calendar-not-moved = Nie przełożono: „{ $title }”.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } dostanie aktualizację.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Zmiany do wysłania
calendar-free = Wolne
calendar-plan-first = Najpierw wyślij albo anuluj zmiany w kalendarzu.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt z „{ $title }”
calendar-move-other = Przenieś drugie
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Dostanie aktualizację kalendarza
# Under that: an email to them too.
calendar-add-message = Dodaj wiadomość
calendar-gets-yes = Dostanie twoje „tak”
calendar-plan-drop = Odrzuć
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = zamiast { $time }
# Beside it: another one is picked.
calendar-change-time = Zmień
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Kliknij nową godzinę: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Nie wysyłaj
calendar-gets-nothing = { $name } nic nie dostanie
calendar-untold = Trzeba samodzielnie powiadomić: { $name }. Spotkanie zostaje na swoim miejscu, dopóki { $name } go nie przeniesie.
calendar-write-to = Napisz: { $name }
calendar-finish-untold = Zakończ bez e-maila
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Zaakceptuj bez e-maila
calendar-send = Wyślij
calendar-move = Przełóż
calendar-yes-and-move = Zaakceptuj i przełóż
calendar-ask-to = Do: { $address }
calendar-ask-from = Od: { $address }
calendar-improve = Ulepsz
calendar-improving = Ulepszanie…
calendar-writing-like-me = Pisanie w twoim stylu…
calendar-help-cut = Odpowiedź urwała się przed końcem. Twoja wiadomość pozostała bez zmian.
calendar-ask-failed = Nie udało się przygotować e-maila. Nic nie wysłano.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Wiadomość nie wspomina o godzinie { $time }.
calendar-no-free-time = W okolicy tego terminu nie ma nic wolnego.
calendar-not-all-read = Na ten dzień nie udało się odczytać wszystkich twoich kalendarzy.

# The email itself, signed with the user's name.
calendar-ask-subject = Czy możemy przełożyć „{ $title }”?
calendar-ask-hello = Cześć { $name },
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = mam wtedy konflikt terminów ({ $day }, { $time }).
calendar-ask-offer = Czy możemy przełożyć nasze spotkanie na inny termin ({ $day }, { $time })?
calendar-ask-offer-same-day = Czy możemy przełożyć nasze spotkanie na { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = czy możemy przełożyć nasze spotkanie ({ $from }, { $was }) na inny termin ({ $day }, { $time })?
calendar-ask-move-same-day = czy możemy przełożyć nasze spotkanie ({ $day }, { $was }) na { $time }?
calendar-ask-thanks = Dziękuję i pozdrawiam
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = przekładam nasze spotkanie ({ $from }, { $was }) na nowy termin ({ $day }, { $time }).
calendar-tell-moved-same-day = przekładam nasze spotkanie ({ $day }, { $was }) na { $time }.

## The Undo pill, and what went wrong

calendar-added = Dodano: { $title }
calendar-saved = Zapisano: { $title }
calendar-moved = Przełożono: { $title }
calendar-deleted = Usunięto: { $title }
calendar-invited-one = Zaproszono: { $name }
calendar-invited-many =
    { $n ->
        [one] Zaproszono { $n } osobę
        [few] Zaproszono { $n } osoby
        [many] Zaproszono { $n } osób
       *[other] Zaproszono { $n } osoby
    }
calendar-answered = Wysłano odpowiedź
calendar-said-yes = { $name } dostanie twoje „tak”
calendar-said-maybe = { $name } dostanie twoje „może”
calendar-said-no = { $name } dostanie twoje „nie”
calendar-asked = Prośba o przełożenie: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Twoje „tak” też nie zostało wysłane.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Twoje „tak” nie zostało wysłane: odpowiedz na zaproszenie, gdy tamta wiadomość zostanie wysłana.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra została zamknięta, zanim kalendarz otrzymał twoją ostatnią zmianę w „{ $title }”. Sprawdź to wydarzenie.
calendar-left-many =
    { $n ->
        [one] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innym wydarzeniu. Sprawdź je.
        [few] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innych wydarzeniach. Sprawdź je.
        [many] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innych wydarzeniach. Sprawdź je.
       *[other] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innego wydarzenia. Sprawdź je.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Wydarzenie „{ $title }” nie jest jeszcze zapisane.
calendar-open-again = Otwórz ponownie
calendar-change-gone = Tego wydarzenia nie ma już w kalendarzu.
calendar-change-outdated = To wydarzenie w międzyczasie się zmieniło. Obejrzyj je ponownie, a potem wprowadź swoją zmianę.
calendar-change-refused = Ten kalendarz nie pozwala ci tego zmienić.
calendar-change-offline = Jesteś offline: kalendarz nie został zmieniony.
calendar-change-failed = Kalendarz nie przyjął zmiany. Spróbuj ponownie.
# The answer never came back.
calendar-change-unsure = Kalendarz nie potwierdził, czy przyjął zmianę. Trwa jego ponowny odczyt.
calendar-change-signed-out = Wylogowano: kalendarz nie został zmieniony. Najpierw zaloguj się ponownie.
calendar-change-busy = Kalendarz na razie nie przyjmuje więcej zmian. Spróbuj ponownie za kilka minut.
calendar-disconnect-failed = Konta nie ma już w Nimbrze, ale nie udało się usunąć wszystkich jego zapisanych danych.

## Settings › Calendar

settings-calendar-accounts = Połączone kalendarze
settings-calendar-count =
    { $n ->
        [one] { $n } kalendarz
        [few] { $n } kalendarze
        [many] { $n } kalendarzy
       *[other] { $n } kalendarza
    }
settings-calendar-remove = Usuń
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra zapomni to konto. Twoje wydarzenia pozostaną w usłudze { $service }.
settings-calendar-connect = Połącz kalendarz
settings-calendar-connect-button = Połącz
settings-calendar-google = Kalendarz Google
settings-calendar-google-detail = Konto Gmail lub Google Workspace
settings-calendar-microsoft = Microsoft 365 i Outlook
settings-calendar-microsoft-detail = Służbowe, szkolne lub osobiste konto Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Konto Zoho Mail lub Zoho Workplace
settings-calendar-space = Przestrzeń każdego konta
settings-calendar-space-detail = Jego wydarzenia są widoczne w tej przestrzeni. W pozostałych widać je tylko jako „Zajęte”.
settings-calendar-notify = Powiadamiaj przed spotkaniami
settings-calendar-notify-detail = O porze przypomnienia ustawionego w wydarzeniu, a jeśli go nie ma, 10 minut przed rozpoczęciem.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = klawisz strony kalendarza

## The sample calendar's calendars

calendar-sample-team = Zespół
calendar-sample-launches = Premiery
calendar-sample-studio = Studio
calendar-sample-personal = Prywatne
calendar-sample-holidays = Święta

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nowy kalendarz
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nowy kalendarz…
calendar-delete-calendar-menu = Usuń…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalendarz
calendar-new-calendar-name = Nazwa kalendarza
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Na koncie { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Połącz inne konto…
calendar-name-too-long = { $service } przyjmuje najwyżej { $n } znaków.
calendar-delete-calendar-title = Usunąć kalendarz „{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Zostanie usunięty z konta { $account } ({ $service }) ze wszystkimi wydarzeniami, na zawsze i dla wszystkich, którym jest udostępniony.
calendar-delete-calendar = Usuń kalendarz
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Dodano kalendarz „{ $name }”
calendar-list-deleted = Usunięto kalendarz „{ $name }”
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalendarz „{ $name }” nie został dodany.
calendar-not-deleted = Kalendarz „{ $name }” nie został usunięty.
calendar-name-taken = To konto ma już kalendarz o tej nazwie.
calendar-not-allowed = { $service } na to nie pozwala.
# The notice's button is “Sign in again”.
calendar-allow-again = Zaloguj się ponownie do { $service }, aby na to pozwolić, i spróbuj jeszcze raz.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Twoje kalendarze
settings-calendar-main = Główny kalendarz konta: nie można go usunąć.
settings-calendar-not-yours = Usunąć go może tylko właściciel.
