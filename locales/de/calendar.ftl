# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-Mails
calendar-side-calendar = Kalender
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalender, { $n } unbeantwortete Einladung
       *[other] Kalender, { $n } unbeantwortete Einladungen
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alle Bereiche
calendar-month-before = Vorheriger Monat
calendar-month-after = Nächster Monat
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Ausgeblendete Kalender erscheinen als „Beschäftigt“.
# Opens Settings › Calendar.
calendar-add = Kalender hinzufügen

## The page

calendar-new-event = Neuer Termin
calendar-today = Heute
# For screen readers: the choice of Day, Week or Month.
calendar-span = Angezeigte Tage
calendar-day = Tag
calendar-week = Woche
calendar-month = Monat
calendar-day-before = Vorheriger Tag
calendar-day-after = Nächster Tag
calendar-week-before = Vorherige Woche
calendar-week-after = Nächste Woche
calendar-week-number = Woche { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Keine Termine
        [one] { $n } Termin
       *[other] { $n } Termine
    }
# Events or guests there is no room for.
calendar-more = { $n } weitere
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Beschäftigt
calendar-untitled = Ohne Titel
calendar-not-answered = Nicht beantwortet

## Connecting an account

calendar-connect-title = Dein Kalender, neben deinen E-Mails
calendar-connect-detail = Verbinde die Kalender, die du schon hast. Nimbra spricht direkt mit ihnen, und deine Termine bleiben auf diesem Computer und in deinem Konto.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service } verbinden
calendar-connecting = Schließe die Anmeldung bei { $service } in deinem Browser ab.
calendar-connect-failed = Die Anmeldung bei { $service } hat nicht geklappt. Versuch es noch einmal.
calendar-connect-sample = Das ist der Beispielkalender. Öffne Nimbra mit deinen eigenen E-Mails, um deinen zu verbinden.
calendar-cancel = Abbrechen
calendar-try-again = Erneut versuchen
calendar-trouble-signed-out = Dieser Kalender ist abgemeldet. Melde dich erneut an, um Neues zu sehen.
calendar-trouble-offline = Offline. Du siehst den Kalender, wie er zuletzt war.
calendar-trouble-busy = Der Anbieter hat Nimbra gebeten, langsamer zu machen. Der Kalender wird in ein paar Minuten neu gelesen.
calendar-trouble-no-client = Diese Version von Nimbra kann sich bei diesem Kalender noch nicht anmelden.
calendar-trouble-other = Dieser Kalender konnte nicht gelesen werden. Du siehst ihn, wie er zuletzt war.

## An event

calendar-close = Schließen
calendar-edit = Bearbeiten
calendar-delete = Löschen
calendar-going = Nimmst du teil?
calendar-yes = Ja
calendar-maybe = Vielleicht
calendar-no = Nein
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Für alle Termine
calendar-this-time = Nur für diesen Termin
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Bei { $service } antworten
# A guest who has not answered.
calendar-waiting = Ausstehend
calendar-organizer = Organisiert
calendar-people =
    { $n ->
        [one] { $n } Gast
       *[other] { $n } Gäste
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } ausstehend
calendar-starts-in =
    { $n ->
        [0] Beginnt jetzt
       *[other] Beginnt in { $n } Min.
    }
calendar-under-way = Läuft gerade
calendar-join = Beitreten
calendar-reminder-start = Erinnerung zu Beginn
calendar-reminder-minutes =
    { $n ->
        [one] Erinnerung { $n } Minute vorher
       *[other] Erinnerung { $n } Minuten vorher
    }
calendar-reminder-hours =
    { $n ->
        [one] Erinnerung { $n } Stunde vorher
       *[other] Erinnerung { $n } Stunden vorher
    }
calendar-reminder-days =
    { $n ->
        [one] Erinnerung { $n } Tag vorher
       *[other] Erinnerung { $n } Tage vorher
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Neue Zeit angefragt: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Da bist du frei
calendar-busy-then = Da bist du beschäftigt
# Which times of a repeating event to delete.
calendar-delete-which = Welche?
calendar-delete-this = Nur diesen
calendar-delete-all = Alle

## An invitation in an email

calendar-on-your-calendar = In deinem Kalender
calendar-show-the-day = Tag zeigen
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Im Kalender von { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Diese E-Mail sagt nicht, um welchen der Termine es geht. Antworte in deinem Kalender.

## The form

calendar-edit-event = Termin bearbeiten
calendar-title = Titel
calendar-start = Beginn
calendar-end = Ende
calendar-calendar = Kalender
calendar-invite-people = Personen einladen
calendar-remove-guest = { $name } entfernen
calendar-nobody-by-that-name = Gib eine vollständige Adresse ein, um jemand Neues einzuladen.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Wähle zuerst aus, wen du einladen möchtest.
calendar-place = Ort oder Link
calendar-add-video = Videolink hinzufügen
calendar-notes = Notizen
calendar-repeat = Wiederholen
calendar-repeat-never = Wird nicht wiederholt
calendar-repeat-daily = Jeden Tag
calendar-repeat-weekdays = Montag bis Freitag
calendar-repeat-weekly = Jede Woche
calendar-repeat-monthly = Jeden Monat
calendar-repeat-yearly = Jedes Jahr
# How long an event is, beside its end.
calendar-minutes = { $n } Min.
calendar-hours = { $n } Std.
calendar-hours-minutes = { $hours } Std. { $minutes } Min.
calendar-guests-get-email = Gäste bekommen eine E-Mail, auf die sie antworten können.
calendar-gets-cancellation = { $name } erfährt, dass der Termin abgesagt ist.
calendar-get-cancellations = { $n } Gäste erfahren, dass der Termin abgesagt ist.
calendar-all-get-cancellation = Die Gäste erfahren, dass der Termin abgesagt ist.
calendar-save = Speichern
calendar-send-update = Änderung senden
calendar-invite-one = { $name } einladen
calendar-invite-many =
    { $n ->
        [one] { $n } Person einladen
       *[other] { $n } Personen einladen
    }
calendar-none-writable = Keiner deiner Kalender nimmt neue Termine an.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, und den anderen verschieben
calendar-say-yes-and-move = Zusagen und { $title } verschieben
calendar-say-yes-and-ask = Zusagen und bitten, { $title } zu verschieben
calendar-suggest-another-time = { $name } um eine andere Zeit bitten
calendar-ask-title = { $name } bitten, { $title } zu verschieben
calendar-move-title = { $title } verschieben
calendar-next-free-times = Deine nächsten freien Zeiten, alle Kalender berücksichtigt
calendar-pick-room-for-both = Wähle eine Zeit, die für beide Platz lässt.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } bekommt eine E-Mail mit deinem Vorschlag: { $time }.
calendar-nobody-told = Nur du bist dabei, also wird niemand benachrichtigt.
calendar-guests-told =
    { $n ->
        [one] { $n } Gast erfährt die neue Zeit.
       *[other] { $n } Gäste erfahren die neue Zeit.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } bekommt deine Zusage.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } wird verschoben auf { $time }.
calendar-not-moved = { $title } wurde nicht verschoben.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } bekommt die Aktualisierung.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Änderungen zum Senden
calendar-free = Frei
calendar-plan-first = Sende oder verwirf zuerst die Änderungen im Kalender.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt mit { $title }
calendar-move-other = Den anderen verschieben
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Bekommt die Kalenderaktualisierung
# Under that: an email to them too.
calendar-add-message = Nachricht hinzufügen
calendar-gets-yes = Bekommt deine Zusage
calendar-plan-drop = Verwerfen
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = statt { $time }
# Beside it: another one is picked.
calendar-change-time = Ändern
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klicken Sie auf die neue Zeit für { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Nicht senden
calendar-gets-nothing = { $name } bekommt nichts
calendar-untold = Du sagst { $name } selbst Bescheid. Der Termin bleibt, wo er ist, bis { $name } ihn verschiebt.
calendar-write-to = { $name } schreiben
calendar-finish-untold = Ohne E-Mail abschließen
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Ohne E-Mail zusagen
calendar-send = Senden
calendar-move = Verschieben
calendar-yes-and-move = Zusagen und verschieben
calendar-ask-to = An { $address }
calendar-ask-from = Von { $address }
calendar-improve = Verbessern
calendar-improving = Wird verbessert …
calendar-writing-like-me = Wird in deinem Stil geschrieben…
calendar-help-cut = Die Antwort wurde abgeschnitten. Deine Nachricht ist unverändert.
calendar-ask-failed = Die E-Mail konnte nicht geschrieben werden. Es wurde nichts gesendet.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Die Nachricht erwähnt { $time } nicht.
calendar-no-free-time = Um diese Zeit herum ist nichts frei.
calendar-not-all-read = Nicht alle deine Kalender konnten für diesen Tag gelesen werden.

# The email itself, signed with the user's name.
calendar-ask-subject = Könnten wir „{ $title }“ verschieben?
calendar-ask-hello = Hallo { $name },
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = ich habe am { $day } um { $time } einen Terminkonflikt.
calendar-ask-offer = Können wir unseren Termin auf { $day } um { $time } verschieben?
calendar-ask-offer-same-day = Können wir unseren Termin auf { $time } verschieben?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = können wir unseren Termin von { $from }, { $was } auf { $day }, { $time } verschieben?
calendar-ask-move-same-day = können wir unseren Termin am { $day } von { $was } auf { $time } verschieben?
calendar-ask-thanks = Vielen Dank und viele Grüße
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = ich habe unseren Termin von { $from }, { $was } auf { $day }, { $time } verschoben.
calendar-tell-moved-same-day = ich habe unseren Termin am { $day } von { $was } auf { $time } verschoben.

## The Undo pill, and what went wrong

calendar-added = { $title } hinzugefügt
calendar-saved = { $title } gespeichert
calendar-moved = { $title } verschoben
calendar-deleted = { $title } gelöscht
calendar-invited-one = { $name } eingeladen
calendar-invited-many =
    { $n ->
        [one] { $n } Person eingeladen
       *[other] { $n } Personen eingeladen
    }
calendar-answered = Beantwortet
calendar-said-yes = { $name } bekommt deine Zusage
calendar-said-maybe = { $name } bekommt dein Vielleicht
calendar-said-no = { $name } bekommt deine Absage
calendar-asked = { $name } wird um eine andere Zeit gebeten
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Auch deine Zusage wurde nicht übermittelt.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Deine Zusage wurde nicht übermittelt: Beantworte die Einladung, sobald diese Nachricht gesendet ist.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra wurde beendet, bevor deine letzte Änderung an „{ $title }“ im Kalender war. Sieh noch einmal nach.
calendar-left-many =
    { $n ->
        [one] Nimbra wurde beendet, bevor deine letzten Änderungen an „{ $title }“ und { $n } weiterem Termin im Kalender waren. Sieh noch einmal nach.
       *[other] Nimbra wurde beendet, bevor deine letzten Änderungen an „{ $title }“ und { $n } weiteren Terminen im Kalender waren. Sieh noch einmal nach.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } ist noch nicht gespeichert.
calendar-open-again = Wieder öffnen
calendar-change-gone = Dieser Termin ist nicht mehr im Kalender.
calendar-change-outdated = Dieser Termin wurde inzwischen geändert. Sieh ihn dir noch einmal an und nimm dann deine Änderung vor.
calendar-change-refused = Dieser Kalender lässt diese Änderung nicht zu.
calendar-change-offline = Offline: Der Kalender wurde nicht geändert.
calendar-change-failed = Der Kalender hat die Änderung nicht angenommen. Versuch es noch einmal.
# The answer never came back.
calendar-change-unsure = Der Kalender hat nicht gemeldet, ob er die Änderung angenommen hat. Er wird gerade neu gelesen.
calendar-change-signed-out = Abgemeldet: Der Kalender wurde nicht geändert. Melde dich zuerst wieder an.
calendar-change-busy = Der Kalender nimmt gerade keine Änderungen mehr an. Versuch es in ein paar Minuten noch einmal.
calendar-disconnect-failed = Das Konto ist aus Nimbra entfernt, aber nicht alles, was davon gespeichert war, konnte gelöscht werden.

## Settings › Calendar

settings-calendar-accounts = Verbundene Kalender
settings-calendar-count =
    { $n ->
        [one] { $n } Kalender
       *[other] { $n } Kalender
    }
settings-calendar-remove = Entfernen
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra vergisst dieses Konto. Deine Termine bleiben bei { $service }.
settings-calendar-connect = Kalender verbinden
settings-calendar-connect-button = Verbinden
settings-calendar-google = Google Kalender
settings-calendar-google-detail = Ein Konto von Gmail oder Google Workspace
settings-calendar-microsoft = Microsoft 365 und Outlook
settings-calendar-microsoft-detail = Ein Microsoft-Konto für Arbeit, Schule oder privat
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Ein Konto von Zoho Mail oder Zoho Workplace
settings-calendar-space = Bereich jedes Kontos
settings-calendar-space-detail = Seine Termine erscheinen dort. In den anderen Bereichen erscheinen sie nur als „Beschäftigt“.
settings-calendar-notify = Vor Besprechungen benachrichtigen
settings-calendar-notify-detail = Zur Erinnerungszeit des Termins, sonst 10 Minuten vor Beginn.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = eine Taste der Kalenderseite

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Produktstarts
calendar-sample-studio = Studio
calendar-sample-personal = Privat
calendar-sample-holidays = Feiertage

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Neuer Kalender
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Neuer Kalender…
calendar-delete-calendar-menu = Löschen…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalender
calendar-new-calendar-name = Name des Kalenders
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = In { $account }, bei { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Weiteres Konto verbinden…
calendar-name-too-long = { $service } erlaubt höchstens { $n } Zeichen.
calendar-delete-calendar-title = Kalender „{ $name }“ löschen?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Er wird mit allen Terminen aus { $account } bei { $service } gelöscht, endgültig und für alle, mit denen er geteilt ist.
calendar-delete-calendar = Kalender löschen
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalender „{ $name }“ hinzugefügt
calendar-list-deleted = Kalender „{ $name }“ gelöscht
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Der Kalender „{ $name }“ wurde nicht hinzugefügt.
calendar-not-deleted = Der Kalender „{ $name }“ wurde nicht gelöscht.
calendar-name-taken = Dieses Konto hat schon einen Kalender mit diesem Namen.
calendar-not-allowed = { $service } erlaubt das nicht.
# The notice's button is “Sign in again”.
calendar-allow-again = Melde dich erneut bei { $service } an, um es zu erlauben, und versuch es dann noch einmal.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Deine Kalender
settings-calendar-main = Hauptkalender des Kontos: Er kann nicht gelöscht werden.
settings-calendar-not-yours = Nur der Eigentümer kann ihn löschen.
