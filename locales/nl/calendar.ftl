# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-mail
calendar-side-calendar = Agenda
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Agenda, { $n } uitnodiging te beantwoorden
       *[other] Agenda, { $n } uitnodigingen te beantwoorden
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alle ruimtes
calendar-month-before = Vorige maand
calendar-month-after = Volgende maand
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Verborgen agenda’s zie je als “Bezet”.
# Opens Settings › Calendar.
calendar-add = Voeg een agenda toe

## The page

calendar-new-event = Nieuwe afspraak
calendar-today = Vandaag
# For screen readers: the choice of Day, Week or Month.
calendar-span = Getoonde dagen
calendar-day = Dag
calendar-week = Week
calendar-month = Maand
calendar-day-before = Vorige dag
calendar-day-after = Volgende dag
calendar-week-before = Vorige week
calendar-week-after = Volgende week
calendar-week-number = Week { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Geen afspraken
        [one] { $n } afspraak
       *[other] { $n } afspraken
    }
# Events or guests there is no room for.
calendar-more = Nog { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Bezet
calendar-untitled = Geen titel
calendar-not-answered = Niet beantwoord

## Connecting an account

calendar-connect-title = Je agenda, naast je e-mail
calendar-connect-detail = Verbind de agenda’s die je al hebt. Nimbra praat er rechtstreeks mee, en je afspraken blijven op deze computer en in je account.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Verbind { $service }
calendar-connecting = Rond het inloggen bij { $service } af in je browser.
calendar-connect-failed = Inloggen bij { $service } is niet gelukt. Probeer het opnieuw.
calendar-connect-sample = Dit is de voorbeeldagenda. Open Nimbra met je eigen e-mail om die van jou te verbinden.
calendar-cancel = Annuleer
calendar-try-again = Probeer opnieuw
calendar-trouble-signed-out = Deze agenda is uitgelogd. Log opnieuw in om te zien wat er nieuw is.
calendar-trouble-offline = Offline. Je ziet de agenda zoals hij was.
calendar-trouble-busy = De provider vroeg Nimbra om rustiger aan te doen. De agenda wordt over een paar minuten opnieuw gelezen.
calendar-trouble-no-client = Deze versie van Nimbra kan nog niet bij die agenda inloggen.
calendar-trouble-other = Deze agenda kon niet worden gelezen. Je ziet hem zoals hij was.

## An event

calendar-close = Sluit
calendar-edit = Wijzig
calendar-delete = Verwijder
calendar-going = Ga je?
calendar-yes = Ja
calendar-maybe = Misschien
calendar-no = Nee
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Alle keren
calendar-this-time = Alleen deze keer
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Antwoord bij { $service }
# A guest who has not answered.
calendar-waiting = In afwachting
calendar-organizer = Organisator
calendar-people =
    { $n ->
        [one] { $n } gast
       *[other] { $n } gasten
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } in afwachting
calendar-starts-in =
    { $n ->
        [0] Begint nu
       *[other] Begint over { $n } min
    }
calendar-under-way = Nu bezig
calendar-join = Neem deel
calendar-reminder-start = Herinnering bij het begin
calendar-reminder-minutes =
    { $n ->
        [one] Herinnering { $n } minuut vooraf
       *[other] Herinnering { $n } minuten vooraf
    }
calendar-reminder-hours =
    { $n ->
        [one] Herinnering { $n } uur vooraf
       *[other] Herinnering { $n } uur vooraf
    }
calendar-reminder-days =
    { $n ->
        [one] Herinnering { $n } dag vooraf
       *[other] Herinnering { $n } dagen vooraf
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Andere tijd gevraagd: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Dan ben je vrij
calendar-busy-then = Dan ben je bezet
# Which times of a repeating event to delete.
calendar-delete-which = Welke?
calendar-delete-this = Deze
calendar-delete-all = Allemaal

## An invitation in an email

calendar-on-your-calendar = In je agenda
calendar-show-the-day = Toon de dag
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = In de agenda van { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = In deze e-mail staat niet om welke keer het gaat. Antwoord in je agenda.

## The form

calendar-edit-event = Wijzig afspraak
calendar-title = Titel
calendar-start = Begint
calendar-end = Eindigt
calendar-calendar = Agenda
calendar-invite-people = Nodig mensen uit
calendar-remove-guest = Verwijder { $name }
calendar-nobody-by-that-name = Typ een volledig adres om iemand anders uit te nodigen.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Kies eerst wie je wilt uitnodigen.
calendar-place = Locatie of link
calendar-add-video = Voeg een videolink toe
calendar-notes = Notities
calendar-repeat = Herhaal
calendar-repeat-never = Wordt niet herhaald
calendar-repeat-daily = Elke dag
calendar-repeat-weekdays = Elke werkdag
calendar-repeat-weekly = Elke week
calendar-repeat-monthly = Elke maand
calendar-repeat-yearly = Elk jaar
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } u
calendar-hours-minutes = { $hours } u { $minutes } min
calendar-guests-get-email = Gasten krijgen een e-mail die ze kunnen beantwoorden.
calendar-gets-cancellation = { $name } krijgt bericht dat de afspraak niet doorgaat.
calendar-get-cancellations = { $n } gasten krijgen bericht dat de afspraak niet doorgaat.
calendar-all-get-cancellation = De gasten krijgen bericht dat de afspraak niet doorgaat.
calendar-save = Bewaar
calendar-send-update = Verstuur wijziging
calendar-invite-one = Nodig { $name } uit
calendar-invite-many =
    { $n ->
        [one] Nodig { $n } persoon uit
       *[other] Nodig { $n } personen uit
    }
calendar-none-writable = In geen van je agenda’s kun je een nieuwe afspraak zetten.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, en verplaats de andere
calendar-say-yes-and-move = Zeg ja en verplaats { $title }
calendar-say-yes-and-ask = Zeg ja en vraag om { $title } te verplaatsen
calendar-suggest-another-time = Vraag { $name } om een andere tijd
calendar-ask-title = Vraag { $name } om { $title } te verplaatsen
calendar-move-title = Verplaats { $title }
calendar-next-free-times = Je eerstvolgende vrije momenten, alle agenda’s meegerekend
calendar-pick-room-for-both = Kies een tijd waarop ze allebei passen.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } krijgt een e-mail met je voorstel: { $time }.
calendar-nobody-told = Alleen jij doet mee, dus niemand krijgt bericht.
calendar-guests-told =
    { $n ->
        [one] { $n } gast krijgt bericht over de nieuwe tijd.
       *[other] { $n } gasten krijgen bericht over de nieuwe tijd.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } krijgt je “Ja”.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } gaat naar { $time }.
calendar-not-moved = { $title } is niet verplaatst.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } krijgt de update.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Te versturen wijzigingen
calendar-free = Vrij
calendar-plan-first = Verstuur of annuleer eerst de wijzigingen in de agenda.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflict met { $title }
calendar-move-other = Verplaats de andere
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Krijgt de agenda-update
# Under that: an email to them too.
calendar-add-message = Bericht toevoegen
calendar-gets-yes = Krijgt je “Ja”
calendar-plan-drop = Gooi weg
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = in plaats van { $time }
# Beside it: another one is picked.
calendar-change-time = Wijzigen
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klik op de nieuwe tijd voor { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Niet versturen
calendar-gets-nothing = { $name } krijgt niets
calendar-untold = Je laat het { $name } zelf weten. De afspraak blijft staan tot { $name } die verzet.
calendar-write-to = Schrijf { $name }
calendar-finish-untold = Afronden zonder e-mail
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Zeg ja zonder e-mail
calendar-send = Verstuur
calendar-move = Verplaats
calendar-yes-and-move = Zeg ja en verplaats
calendar-ask-to = Aan { $address }
calendar-ask-from = Van { $address }
calendar-improve = Verbeter
calendar-improving = Verbeteren…
calendar-writing-like-me = Schrijven in jouw stijl…
calendar-help-cut = Het antwoord werd afgekapt. Je bericht is niet veranderd.
calendar-ask-failed = De e-mail kon niet worden geschreven. Er is niets verstuurd.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = In het bericht staat { $time } niet.
calendar-no-free-time = Rond die tijd is er niets vrij.
calendar-not-all-read = Niet al je agenda’s konden voor die dag worden gelezen.

# The email itself, signed with the user's name.
calendar-ask-subject = Kunnen we “{ $title }” verplaatsen?
calendar-ask-hello = Hallo { $name },
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Ik heb een conflict op { $day } om { $time }.
calendar-ask-offer = Kunnen we onze afspraak verzetten naar { $day } om { $time }?
calendar-ask-offer-same-day = Kunnen we onze afspraak verzetten naar { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Kunnen we onze afspraak van { $from } om { $was } verzetten naar { $day } om { $time }?
calendar-ask-move-same-day = Kunnen we onze afspraak van { $day } om { $was } verzetten naar { $time }?
calendar-ask-thanks = Alvast bedankt,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Ik heb onze afspraak van { $from } om { $was } verzet naar { $day } om { $time }.
calendar-tell-moved-same-day = Ik heb onze afspraak van { $day } om { $was } verzet naar { $time }.

## The Undo pill, and what went wrong

calendar-added = { $title } toegevoegd
calendar-saved = { $title } bewaard
calendar-moved = { $title } verplaatst
calendar-deleted = { $title } verwijderd
calendar-invited-one = { $name } uitgenodigd
calendar-invited-many =
    { $n ->
        [one] { $n } persoon uitgenodigd
       *[other] { $n } personen uitgenodigd
    }
calendar-answered = Antwoord gegeven
calendar-said-yes = { $name } krijgt je “Ja”
calendar-said-maybe = { $name } krijgt je “Misschien”
calendar-said-no = { $name } krijgt je “Nee”
calendar-asked = { $name } wordt om een andere tijd gevraagd
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Je “Ja” is ook niet doorgegeven.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Je “Ja” is niet doorgegeven: beantwoord de uitnodiging zodra dat bericht is verstuurd.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra stopte voordat je laatste wijziging van “{ $title }” in je agenda stond. Kijk er nog eens naar.
calendar-left-many =
    { $n ->
        [one] Nimbra stopte voordat je laatste wijzigingen van “{ $title }” en { $n } andere afspraak in je agenda stonden. Kijk er nog eens naar.
       *[other] Nimbra stopte voordat je laatste wijzigingen van “{ $title }” en { $n } andere afspraken in je agenda stonden. Kijk er nog eens naar.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } is nog niet bewaard.
calendar-open-again = Open weer
calendar-change-gone = Die afspraak staat niet meer in de agenda.
calendar-change-outdated = Die afspraak is intussen veranderd. Kijk er nog eens naar en maak dan je wijziging.
calendar-change-refused = Die agenda staat deze wijziging niet toe.
calendar-change-offline = Offline: de agenda is niet gewijzigd.
calendar-change-failed = De agenda nam de wijziging niet over. Probeer het opnieuw.
# The answer never came back.
calendar-change-unsure = De agenda liet niet weten of de wijziging is overgenomen. Hij wordt opnieuw gelezen.
calendar-change-signed-out = Uitgelogd: de agenda is niet gewijzigd. Log eerst opnieuw in.
calendar-change-busy = De agenda neemt nu even geen wijzigingen meer aan. Probeer het over een paar minuten opnieuw.
calendar-disconnect-failed = Het account is weg uit Nimbra, maar niet alles wat ervan was bewaard, kon worden verwijderd.

## Settings › Calendar

settings-calendar-accounts = Verbonden agenda’s
settings-calendar-count =
    { $n ->
        [one] { $n } agenda
       *[other] { $n } agenda’s
    }
settings-calendar-remove = Verwijder
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra vergeet dit account. Je afspraken blijven bij { $service }.
settings-calendar-connect = Verbind een agenda
settings-calendar-connect-button = Verbind
settings-calendar-google = Google Agenda
settings-calendar-google-detail = Een account van Gmail of Google Workspace
settings-calendar-microsoft = Microsoft 365 en Outlook
settings-calendar-microsoft-detail = Een Microsoft-account voor werk, school of privé
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Een account van Zoho Mail of Zoho Workplace
settings-calendar-space = Ruimte van elk account
settings-calendar-space-detail = De afspraken ervan zie je daar. In de andere ruimtes zie je ze alleen als “Bezet”.
settings-calendar-notify = Melding vóór vergaderingen
settings-calendar-notify-detail = Op het moment van de herinnering van de afspraak, anders 10 minuten voor het begin.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = een toets van de agendapagina

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Lanceringen
calendar-sample-studio = Studio
calendar-sample-personal = Persoonlijk
calendar-sample-holidays = Feestdagen

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nieuwe agenda
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nieuwe agenda…
calendar-delete-calendar-menu = Verwijder…
# For screen readers: what that menu is about.
calendar-menu-a11y = Agenda
calendar-new-calendar-name = Naam van de agenda
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = In { $account }, bij { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Verbind een ander account…
calendar-name-too-long = { $service } staat hoogstens { $n } tekens toe.
calendar-delete-calendar-title = De agenda ‘{ $name }’ verwijderen?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Hij wordt met alle activiteiten uit { $account } bij { $service } verwijderd, voorgoed en voor iedereen met wie hij is gedeeld.
calendar-delete-calendar = Verwijder agenda
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Agenda ‘{ $name }’ toegevoegd
calendar-list-deleted = Agenda ‘{ $name }’ verwijderd
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = De agenda ‘{ $name }’ is niet toegevoegd.
calendar-not-deleted = De agenda ‘{ $name }’ is niet verwijderd.
calendar-name-taken = Dat account heeft al een agenda met die naam.
calendar-not-allowed = { $service } staat dit niet toe.
# The notice's button is “Sign in again”.
calendar-allow-again = Log opnieuw in bij { $service } om dit toe te staan en probeer het dan nog eens.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Je agenda’s
settings-calendar-main = Hoofdagenda van het account: kan niet worden verwijderd.
settings-calendar-not-yours = Alleen de eigenaar kan hem verwijderen.
