# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Pošta
calendar-side-calendar = Kalendář
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalendář, { $n } pozvánka bez odpovědi
        [few] Kalendář, { $n } pozvánky bez odpovědi
        [many] Kalendář, { $n } pozvánky bez odpovědi
       *[other] Kalendář, { $n } pozvánek bez odpovědi
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Všechny prostory
calendar-month-before = Předchozí měsíc
calendar-month-after = Další měsíc
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Skryté kalendáře se zobrazují jako „Obsazeno“.
# Opens Settings › Calendar.
calendar-add = Přidat kalendář

## The page

calendar-new-event = Nová událost
calendar-today = Dnes
# For screen readers: the choice of Day, Week or Month.
calendar-span = Zobrazené dny
calendar-day = Den
calendar-week = Týden
calendar-month = Měsíc
calendar-day-before = Předchozí den
calendar-day-after = Další den
calendar-week-before = Předchozí týden
calendar-week-after = Další týden
calendar-week-number = { $n }. týden
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Žádné události
        [one] { $n } událost
        [few] { $n } události
        [many] { $n } události
       *[other] { $n } událostí
    }
# Events or guests there is no room for.
calendar-more = Další: { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Obsazeno
calendar-untitled = Bez názvu
calendar-not-answered = Bez odpovědi

## Connecting an account

calendar-connect-title = Tvůj kalendář vedle pošty
calendar-connect-detail = Připoj kalendáře, které už máš. Nimbra s nimi komunikuje přímo a tvé události zůstávají na tomto počítači a ve tvém účtu.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Připojit { $service }
calendar-connecting = Dokonči přihlášení přes { $service } v prohlížeči.
calendar-connect-failed = Přihlášení přes { $service } se nepodařilo. Zkus to znovu.
calendar-connect-sample = Tohle je ukázkový kalendář. Otevři Nimbru s vlastní poštou a připoj si ten svůj.
calendar-cancel = Zrušit
calendar-try-again = Zkusit znovu
calendar-trouble-signed-out = Tento kalendář je odhlášený. Přihlas se znovu a uvidíš, co je nového.
calendar-trouble-offline = Jsi offline. Zobrazuje se poslední načtená verze kalendáře.
calendar-trouble-busy = Služba požádala Nimbru, aby zpomalila. Kalendář se znovu načte za pár minut.
calendar-trouble-no-client = Tato verze Nimbry se k tomuto kalendáři zatím přihlásit neumí.
calendar-trouble-other = Tento kalendář se nepodařilo načíst. Zobrazuje se jeho poslední načtená verze.

## An event

calendar-close = Zavřít
calendar-edit = Upravit
calendar-delete = Smazat
calendar-going = Zúčastníš se?
calendar-yes = Ano
calendar-maybe = Možná
calendar-no = Ne
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Pokaždé
calendar-this-time = Jen tentokrát
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Odpovědět přes { $service }
# A guest who has not answered.
calendar-waiting = Bez odpovědi
calendar-organizer = Organizátor
calendar-people =
    { $n ->
        [one] { $n } účastník
        [few] { $n } účastníci
        [many] { $n } účastníka
       *[other] { $n } účastníků
    }
calendar-count-yes = ano: { $n }
calendar-count-waiting = bez odpovědi: { $n }
calendar-starts-in =
    { $n ->
        [0] Právě začíná
       *[other] Začíná za { $n } min
    }
calendar-under-way = Probíhá
calendar-join = Připojit se
calendar-reminder-start = Připomenutí na začátku
calendar-reminder-minutes =
    { $n ->
        [one] Připomenutí { $n } minutu předem
        [few] Připomenutí { $n } minuty předem
        [many] Připomenutí { $n } minuty předem
       *[other] Připomenutí { $n } minut předem
    }
calendar-reminder-hours =
    { $n ->
        [one] Připomenutí { $n } hodinu předem
        [few] Připomenutí { $n } hodiny předem
        [many] Připomenutí { $n } hodiny předem
       *[other] Připomenutí { $n } hodin předem
    }
calendar-reminder-days =
    { $n ->
        [one] Připomenutí { $n } den předem
        [few] Připomenutí { $n } dny předem
        [many] Připomenutí { $n } dne předem
       *[other] Připomenutí { $n } dní předem
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Žádost o přesun na { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = V tu dobu máš volno
calendar-busy-then = V tu dobu už něco máš
# Which times of a repeating event to delete.
calendar-delete-which = Které smazat?
calendar-delete-this = Jen tuto
calendar-delete-all = Všechny

## An invitation in an email

calendar-on-your-calendar = Ve tvém kalendáři
calendar-show-the-day = Zobrazit den
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = V kalendáři účtu { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Z tohoto e-mailu není jasné, kterého termínu se týká. Odpověz v kalendáři.

## The form

calendar-edit-event = Upravit událost
calendar-title = Název
calendar-start = Začátek
calendar-end = Konec
calendar-calendar = Kalendář
calendar-invite-people = Pozvat lidi
calendar-remove-guest = Odebrat: { $name }
calendar-nobody-by-that-name = Chceš-li pozvat někoho nového, zadej celou adresu.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Nejdřív vyber, koho máš na mysli.
calendar-place = Místo nebo odkaz
calendar-add-video = Přidat odkaz na videohovor
calendar-notes = Poznámky
calendar-repeat = Opakování
calendar-repeat-never = Neopakuje se
calendar-repeat-daily = Každý den
calendar-repeat-weekdays = Každý pracovní den
calendar-repeat-weekly = Každý týden
calendar-repeat-monthly = Každý měsíc
calendar-repeat-yearly = Každý rok
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes } min
calendar-guests-get-email = Účastníci dostanou e-mail, na který mohou odpovědět.
calendar-gets-cancellation = { $name } dostane zprávu o zrušení.
calendar-get-cancellations =
    { $n ->
        [one] { $n } účastník dostane zprávu o zrušení.
        [few] { $n } účastníci dostanou zprávu o zrušení.
        [many] { $n } účastníka dostane zprávu o zrušení.
       *[other] { $n } účastníků dostane zprávu o zrušení.
    }
calendar-all-get-cancellation = Účastníci dostanou zprávu o zrušení.
calendar-save = Uložit
calendar-send-update = Odeslat aktualizaci
calendar-invite-one = Pozvat: { $name }
calendar-invite-many =
    { $n ->
        [one] Pozvat { $n } člověka
        [few] Pozvat { $n } lidi
        [many] Pozvat { $n } člověka
       *[other] Pozvat { $n } lidí
    }
calendar-none-writable = Do žádného z tvých kalendářů nejde přidat událost.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ano, a přesunout tu druhou
calendar-say-yes-and-move = Přijmout a přesunout „{ $title }“
calendar-say-yes-and-ask = Přijmout a požádat o přesun „{ $title }“
calendar-suggest-another-time = Navrhnout jiný čas ({ $name })
calendar-ask-title = Požádat o přesun „{ $title }“ ({ $name })
calendar-move-title = Přesunout „{ $title }“
calendar-next-free-times = Nejbližší volné termíny podle všech tvých kalendářů
calendar-pick-room-for-both = Vyber čas, kdy se dá stihnout obojí.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } dostane e-mail s prosbou o termín { $time }.
calendar-nobody-told = Nikdo další se neúčastní, takže se nikomu nic nepošle.
calendar-guests-told =
    { $n ->
        [one] { $n } účastník se dozví o novém čase.
        [few] { $n } účastníci se dozvědí o novém čase.
        [many] { $n } účastníka se dozví o novém čase.
       *[other] { $n } účastníků se dozví o novém čase.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } dostane tvé „ano“.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = „{ $title }“: nový termín { $time }.
calendar-not-moved = Událost „{ $title }“ se nepřesunula.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } dostane aktualizaci.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Změny k odeslání
calendar-free = Volno
calendar-plan-first = Nejdřív odešli nebo zruš změny v kalendáři.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt s „{ $title }“
calendar-move-other = Přesunout tu druhou
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Dostane aktualizaci kalendáře
# Under that: an email to them too.
calendar-add-message = Přidat zprávu
calendar-gets-yes = Dostane tvé „ano“
calendar-plan-drop = Zahodit
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = místo { $time }
# Beside it: another one is picked.
calendar-change-time = Změnit
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klikněte na nový čas pro { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Neposílat
calendar-gets-nothing = { $name } nic nedostane
calendar-untold = Dát vědět musíš ty: { $name }. Schůzka zůstane, kde je, dokud ji { $name } nepřesune.
calendar-write-to = Napsat: { $name }
calendar-finish-untold = Dokončit bez e-mailu
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Přijmout bez e-mailu
calendar-send = Odeslat
calendar-move = Přesunout
calendar-yes-and-move = Přijmout a přesunout
calendar-ask-to = Komu: { $address }
calendar-ask-from = Od: { $address }
calendar-improve = Vylepšit
calendar-improving = Vylepšování…
calendar-writing-like-me = Píše se tvým stylem…
calendar-help-cut = Odpověď skončila předčasně. Tvá zpráva zůstala beze změny.
calendar-ask-failed = E-mail se nepodařilo sestavit. Nic se neodeslalo.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Ve zprávě není uvedený čas { $time }.
calendar-no-free-time = Kolem tohoto termínu není nic volného.
calendar-not-all-read = Pro tento den se nepodařilo načíst všechny tvé kalendáře.

# The email itself, signed with the user's name.
calendar-ask-subject = Můžeme přesunout „{ $title }“?
calendar-ask-hello = Ahoj { $name },
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = koliduje mi to s něčím jiným ({ $day }, { $time }).
calendar-ask-offer = Nepřesuneme naši schůzku na jiný termín ({ $day }, { $time })?
calendar-ask-offer-same-day = Nepřesuneme naši schůzku na { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = nepřesuneme naši schůzku ({ $from }, { $was }) na jiný termín ({ $day }, { $time })?
calendar-ask-move-same-day = nepřesuneme naši schůzku ({ $day }, { $was }) na { $time }?
calendar-ask-thanks = Předem díky
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = přesouvám naši schůzku ({ $from }, { $was }) na nový termín ({ $day }, { $time }).
calendar-tell-moved-same-day = přesouvám naši schůzku ({ $day }, { $was }) na { $time }.

## The Undo pill, and what went wrong

calendar-added = Přidáno: { $title }
calendar-saved = Uloženo: { $title }
calendar-moved = Přesunuto: { $title }
calendar-deleted = Smazáno: { $title }
calendar-invited-one = Pozvánka odeslána: { $name }
calendar-invited-many =
    { $n ->
        [one] Pozván { $n } člověk
        [few] Pozváni { $n } lidé
        [many] Pozváno { $n } člověka
       *[other] Pozváno { $n } lidí
    }
calendar-answered = Odpověď odeslána
calendar-said-yes = { $name } dostane tvé „ano“
calendar-said-maybe = { $name } dostane tvé „možná“
calendar-said-no = { $name } dostane tvé „ne“
calendar-asked = Žádost o přesun: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Neodeslalo se ani tvé „ano“.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Tvé „ano“ se neodeslalo: odpověz na pozvánku, až tamta zpráva odejde.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra se ukončila dřív, než kalendář dostal tvou poslední změnu události „{ $title }“. Podívej se na ni znovu.
calendar-left-many =
    { $n ->
        [one] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } další. Podívej se na ně znovu.
        [few] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } dalších. Podívej se na ně znovu.
        [many] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } další. Podívej se na ně znovu.
       *[other] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } dalších. Podívej se na ně znovu.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Událost „{ $title }“ ještě není uložená.
calendar-open-again = Znovu otevřít
calendar-change-gone = Tato událost už v kalendáři není.
calendar-change-outdated = Tato událost se mezitím změnila. Podívej se na ni znovu a pak ji uprav.
calendar-change-refused = Tento kalendář ti to změnit nedovolí.
calendar-change-offline = Jsi offline: kalendář se nezměnil.
calendar-change-failed = Kalendář změnu nepřijal. Zkus to znovu.
# The answer never came back.
calendar-change-unsure = Kalendář nepotvrdil, jestli změnu přijal. Právě se znovu načítá.
calendar-change-signed-out = Odhlášeno: kalendář se nezměnil. Nejdřív se znovu přihlas.
calendar-change-busy = Kalendář teď další změny nepřijímá. Zkus to znovu za pár minut.
calendar-disconnect-failed = Účet už v Nimbře není, ale nepodařilo se smazat vše, co z něj bylo uložené.

## Settings › Calendar

settings-calendar-accounts = Připojené kalendáře
settings-calendar-count =
    { $n ->
        [one] { $n } kalendář
        [few] { $n } kalendáře
        [many] { $n } kalendáře
       *[other] { $n } kalendářů
    }
settings-calendar-remove = Odebrat
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra tento účet zapomene. Tvé události zůstanou ve službě { $service }.
settings-calendar-connect = Připojit kalendář
settings-calendar-connect-button = Připojit
settings-calendar-google = Kalendář Google
settings-calendar-google-detail = Účet Gmail nebo Google Workspace
settings-calendar-microsoft = Microsoft 365 a Outlook
settings-calendar-microsoft-detail = Pracovní, školní nebo osobní účet Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Účet Zoho Mail nebo Zoho Workplace
settings-calendar-space = Prostor každého účtu
settings-calendar-space-detail = Jeho události se zobrazují v tomto prostoru. V ostatních jsou vidět jen jako „Obsazeno“.
settings-calendar-notify = Upozorňovat na schůzky
settings-calendar-notify-detail = V čase připomenutí události, jinak 10 minut před začátkem.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = klávesa stránky kalendáře

## The sample calendar's calendars

calendar-sample-team = Tým
calendar-sample-launches = Premiéry
calendar-sample-studio = Studio
calendar-sample-personal = Osobní
calendar-sample-holidays = Svátky

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nový kalendář
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nový kalendář…
calendar-delete-calendar-menu = Smazat…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalendář
calendar-new-calendar-name = Název kalendáře
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = V účtu { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Připojit další účet…
calendar-name-too-long = { $service } povoluje nejvýš { $n } znaků.
calendar-delete-calendar-title = Smazat kalendář „{ $name }“?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Smaže se z účtu { $account } ({ $service }) se všemi událostmi, navždy a pro všechny, se kterými je sdílený.
calendar-delete-calendar = Smazat kalendář
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalendář „{ $name }“ přidán
calendar-list-deleted = Kalendář „{ $name }“ smazán
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalendář „{ $name }“ nebyl přidán.
calendar-not-deleted = Kalendář „{ $name }“ nebyl smazán.
calendar-name-taken = Tento účet už kalendář s tímto názvem má.
calendar-not-allowed = { $service } to nepovoluje.
# The notice's button is “Sign in again”.
calendar-allow-again = Přihlas se znovu k { $service } a povol to, pak to zkus ještě jednou.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Tvoje kalendáře
settings-calendar-main = Hlavní kalendář účtu: nelze ho smazat.
settings-calendar-not-yours = Smazat ho může jen vlastník.
