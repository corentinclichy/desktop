### The Mac's desktop widgets (macos/Widgets).

# Under the number of unread conversations.
widgets-unread = Non lus
# The widgets' headings.
widgets-accounts = Comptes
widgets-inbox = Boîte de réception
# Beside the Inbox widget's heading. $count is at least 1.
widgets-unread-count =
    { $count ->
        [one] { $count } non lu
       *[other] { $count } non lus
    }

# The Today widget: its heading over the people who haven't answered, where a small one has
# little room. The others are the page's own (ai.ftl).
widgets-today-waiting = En attente
# Under the first two of those who need the user. $count is at least 1.
widgets-today-more =
    { $count ->
        [one] et { $count } autre
       *[other] et { $count } autres
    }
# In place of the day, before it is prepared, and with writing help turned off.
widgets-today-not-ready = Votre journée n’est pas encore prête.
widgets-today-off = Configurez l’aide à l’écriture dans Nimbra pour voir votre journée.

## The gallery where a widget is picked, and what a widget says while Nimbra is closed. Read
## by scripts/widget-strings.py, for macOS: plain text only, no variables or terms.

widgets-gallery-unread = Non lus
widgets-gallery-unread-about = Vos e-mails non lus, tous comptes confondus.
widgets-gallery-accounts = Comptes
widgets-gallery-accounts-about = Les e-mails non lus de chacun de vos comptes.
widgets-gallery-inbox = Boîte de réception
widgets-gallery-inbox-about = Vos derniers e-mails, tous comptes confondus.
widgets-gallery-today = Aujourd’hui
widgets-gallery-today-about = Qui attend quelque chose de vous, qui ne vous a pas répondu et ce qui est bon à savoir.
# The heading over made-up emails, as on the Today page.
widgets-gallery-today-needs = À traiter
# Subjects of made-up emails, shown in the gallery's pictures.
widgets-gallery-sample-lunch = On déjeune jeudi ?
widgets-gallery-sample-photos = Photos du week-end
widgets-gallery-sample-notes = Notes de ce matin
# What a widget says while Nimbra is closed.
widgets-closed = Ouvrez Nimbra pour voir vos e-mails.
