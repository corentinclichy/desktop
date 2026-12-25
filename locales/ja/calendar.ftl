# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = メール
calendar-side-calendar = カレンダー
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
       *[other] カレンダー、未回答の招待{ $n }件
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = すべてのスペース
calendar-month-before = 前の月
calendar-month-after = 次の月
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = 非表示のカレンダーは「予定あり」とだけ表示されます。
# Opens Settings › Calendar.
calendar-add = カレンダーを追加

## The page

calendar-new-event = 新規予定
calendar-today = 今日
# For screen readers: the choice of Day, Week or Month.
calendar-span = 表示期間
calendar-day = 日
calendar-week = 週
calendar-month = 月
calendar-day-before = 前の日
calendar-day-after = 次の日
calendar-week-before = 前の週
calendar-week-after = 次の週
calendar-week-number = 第{ $n }週
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] 予定なし
       *[other] { $n }件の予定
    }
# Events or guests there is no room for.
calendar-more = +{ $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = 予定あり
calendar-untitled = タイトルなし
calendar-not-answered = 未回答

## Connecting an account

calendar-connect-title = メールのすぐ横にカレンダーを
calendar-connect-detail = すでにお使いのカレンダーを接続できます。Nimbraはカレンダーと直接やり取りし、予定がこのコンピュータとご自分のアカウントの外に出ることはありません。
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service }を接続
calendar-connecting = ブラウザで{ $service }へのサインインを完了してください。
calendar-connect-failed = { $service }にサインインできませんでした。もう一度お試しください。
calendar-connect-sample = これはサンプルのカレンダーです。ご自分のカレンダーを接続するには、ご自分のメールでNimbraを開いてください。
calendar-cancel = キャンセル
calendar-try-again = もう一度試す
calendar-trouble-signed-out = このカレンダーはサインアウトしています。最新の予定を見るには、もう一度サインインしてください。
calendar-trouble-offline = オフラインです。前回読み込んだカレンダーを表示しています。
calendar-trouble-busy = プロバイダから速度を落とすよう求められました。数分後にもう一度読み込みます。
calendar-trouble-no-client = このバージョンのNimbraは、まだこのカレンダーにサインインできません。
calendar-trouble-other = このカレンダーを読み込めませんでした。前回読み込んだ内容を表示しています。

## An event

calendar-close = 閉じる
calendar-edit = 編集
calendar-delete = 削除
calendar-going = 出席しますか？
calendar-yes = 出席
calendar-maybe = 未定
calendar-no = 欠席
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = 毎回
calendar-this-time = 今回のみ
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = { $service }で回答
# A guest who has not answered.
calendar-waiting = 未回答
calendar-organizer = 主催者
calendar-people =
    { $n ->
       *[other] ゲスト{ $n }人
    }
calendar-count-yes = 出席{ $n }人
calendar-count-waiting = 未回答{ $n }人
calendar-starts-in =
    { $n ->
        [0] まもなく開始
       *[other] { $n }分後に開始
    }
calendar-under-way = 進行中
calendar-join = 参加
calendar-reminder-start = 開始時に通知
calendar-reminder-minutes =
    { $n ->
       *[other] { $n }分前に通知
    }
calendar-reminder-hours =
    { $n ->
       *[other] { $n }時間前に通知
    }
calendar-reminder-days =
    { $n ->
       *[other] { $n }日前に通知
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = { $time }への変更を依頼済み
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = この時間は空いています
calendar-busy-then = この時間は予定があります
# Which times of a repeating event to delete.
calendar-delete-which = どれを削除しますか？
calendar-delete-this = この回のみ
calendar-delete-all = すべての回

## An invitation in an email

calendar-on-your-calendar = カレンダーに登録済み
calendar-show-the-day = この日を表示
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = { $address }のカレンダーに登録済み
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = このメールからは、どの回のことかわかりません。カレンダーで回答してください。

## The form

calendar-edit-event = 予定を編集
calendar-title = タイトル
calendar-start = 開始
calendar-end = 終了
calendar-calendar = カレンダー
calendar-invite-people = ゲストを招待
calendar-remove-guest = { $name }さんを外す
calendar-nobody-by-that-name = 新しい人を招待するには、メールアドレス全体を入力してください。
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = 招待する人を先に選んでください。
calendar-place = 場所またはリンク
calendar-add-video = ビデオ会議のリンクを追加
calendar-notes = メモ
calendar-repeat = 繰り返し
calendar-repeat-never = 繰り返さない
calendar-repeat-daily = 毎日
calendar-repeat-weekdays = 毎週平日
calendar-repeat-weekly = 毎週
calendar-repeat-monthly = 毎月
calendar-repeat-yearly = 毎年
# How long an event is, beside its end.
calendar-minutes = { $n }分
calendar-hours = { $n }時間
calendar-hours-minutes = { $hours }時間{ $minutes }分
calendar-guests-get-email = ゲストには、回答できるメールが届きます。
calendar-gets-cancellation = { $name }さんにキャンセルの連絡が届きます。
calendar-get-cancellations = ゲスト{ $n }人にキャンセルの連絡が届きます。
calendar-all-get-cancellation = ゲスト全員にキャンセルの連絡が届きます。
calendar-save = 保存
calendar-send-update = 更新を送信
calendar-invite-one = { $name }さんを招待
calendar-invite-many =
    { $n ->
       *[other] { $n }人を招待
    }
calendar-none-writable = 新しい予定を追加できるカレンダーがありません。

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = 出席し、もう一方を変更
calendar-say-yes-and-move = 出席と回答して「{ $title }」の時間を変更
calendar-say-yes-and-ask = 出席と回答して「{ $title }」の時間変更を依頼
calendar-suggest-another-time = { $name }さんに別の時間を依頼
calendar-ask-title = { $name }さんに「{ $title }」の時間変更を依頼
calendar-move-title = 「{ $title }」の時間を変更
calendar-next-free-times = 次に空いている時間（すべてのカレンダーを確認済み）
calendar-pick-room-for-both = 両方の予定が重ならない時間を選んでください。
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name }さんに、{ $time }への変更をお願いするメールが届きます。
calendar-nobody-told = ほかにゲストがいないため、誰にも通知されません。
calendar-guests-told =
    { $n ->
       *[other] ゲスト{ $n }人に新しい時間が通知されます。
    }
# After one of the three above.
calendar-gets-your-yes = { $name }さんに出席の回答が届きます。
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = 「{ $title }」は{ $time }に変更されます。
calendar-not-moved = 「{ $title }」の時間は変更されていません。
# The only guest of a meeting that moves.
calendar-gets-update = { $name }さんに変更が通知されます。
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = 送信前の変更
calendar-free = 空き
calendar-plan-first = 先にカレンダーの変更を送信するか、キャンセルしてください。
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = 「{ $title }」と重複
calendar-move-other = もう一方を移動
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = カレンダーの更新が届きます
# Under that: an email to them too.
calendar-add-message = メッセージを追加
calendar-gets-yes = 出席の回答が届きます
calendar-plan-drop = 破棄
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = 変更前：{ $time }
# Beside it: another one is picked.
calendar-change-time = 変更
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = 「{ $title }」の新しい時間をクリック
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = 送信しない
calendar-gets-nothing = { $name }さんには何も届きません
calendar-untold = { $name }さんにはご自身で伝えてください。{ $name }さんが変更するまで、予定は元の時間のままです。
calendar-write-to = { $name }さんに書く
calendar-finish-untold = メールなしで完了
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = メールなしで出席と回答
calendar-send = 送信
calendar-move = 時間を変更
calendar-yes-and-move = 出席と回答して変更
calendar-ask-to = 宛先：{ $address }
calendar-ask-from = 差出人：{ $address }
calendar-improve = 改善
calendar-improving = 改善中…
calendar-writing-like-me = あなたの文体で作成中…
calendar-help-cut = 回答が途中で切れました。メッセージは元のままです。
calendar-ask-failed = メールを作成できませんでした。何も送信されていません。
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = メッセージに{ $time }が書かれていません。
calendar-no-free-time = その前後に空いている時間はありません。
calendar-not-all-read = その日の予定を読み込めなかったカレンダーがあります。

# The email itself, signed with the user's name.
calendar-ask-subject = 「{ $title }」の日程変更のお願い
calendar-ask-hello = { $name }さん、お疲れさまです。
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = { $day } { $time }は別の予定と重なっています。
calendar-ask-offer = 打ち合わせを{ $day } { $time }に変更できますか？
calendar-ask-offer-same-day = 打ち合わせを{ $time }に変更できますか？
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = { $from } { $was }の打ち合わせを{ $day } { $time }に変更できますか？
calendar-ask-move-same-day = { $day } { $was }の打ち合わせを{ $time }に変更できますか？
calendar-ask-thanks = よろしくお願いいたします。
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = { $from } { $was }の打ち合わせを{ $day } { $time }に変更しました。
calendar-tell-moved-same-day = { $day } { $was }の打ち合わせを{ $time }に変更しました。

## The Undo pill, and what went wrong

calendar-added = 「{ $title }」を追加しました
calendar-saved = 「{ $title }」を保存しました
calendar-moved = 「{ $title }」の時間を変更しました
calendar-deleted = 「{ $title }」を削除しました
calendar-invited-one = { $name }さんを招待しました
calendar-invited-many =
    { $n ->
       *[other] { $n }人を招待しました
    }
calendar-answered = 回答しました
calendar-said-yes = { $name }さんに出席と回答しました
calendar-said-maybe = { $name }さんに未定と回答しました
calendar-said-no = { $name }さんに欠席と回答しました
calendar-asked = { $name }さんに時間の変更を依頼中
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = 出席の回答も送られていません。
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = 出席の回答はまだ送られていません。メッセージが送信されたら、招待に回答してください。
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = 「{ $title }」への最後の変更がカレンダーに届く前に、Nimbraが終了しました。もう一度確認してください。
calendar-left-many =
    { $n ->
       *[other] 「{ $title }」とほか{ $n }件の予定への最後の変更がカレンダーに届く前に、Nimbraが終了しました。もう一度確認してください。
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = 「{ $title }」はまだ保存されていません。
calendar-open-again = もう一度開く
calendar-change-gone = その予定はもうカレンダーにありません。
calendar-change-outdated = その予定は、その間に変更されていました。もう一度確認してから、変更し直してください。
calendar-change-refused = このカレンダーでは、この変更はできません。
calendar-change-offline = オフラインのため、カレンダーは変更されませんでした。
calendar-change-failed = 変更がカレンダーに反映されませんでした。もう一度お試しください。
# The answer never came back.
calendar-change-unsure = 変更が反映されたかどうか、カレンダーから返答がありませんでした。もう一度読み込んでいます。
calendar-change-signed-out = サインアウトしているため、カレンダーは変更されませんでした。先にもう一度サインインしてください。
calendar-change-busy = カレンダーは今、これ以上の変更を受け付けていません。数分後にもう一度お試しください。
calendar-disconnect-failed = アカウントはNimbraから削除されましたが、保存されていたデータの一部を削除できませんでした。

## Settings › Calendar

settings-calendar-accounts = 接続済みのカレンダー
settings-calendar-count =
    { $n ->
       *[other] { $n }個のカレンダー
    }
settings-calendar-remove = 削除
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = このアカウントをNimbraから削除します。予定は{ $service }に残ります。
settings-calendar-connect = カレンダーを接続
settings-calendar-connect-button = 接続
settings-calendar-google = Googleカレンダー
settings-calendar-google-detail = GmailまたはGoogle Workspaceのアカウント
settings-calendar-microsoft = Microsoft 365とOutlook
settings-calendar-microsoft-detail = 職場、学校、または個人のMicrosoftアカウント
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho MailまたはZoho Workplaceのアカウント
settings-calendar-space = 各アカウントのスペース
settings-calendar-space-detail = 予定はそのスペースに表示されます。ほかのスペースでは「予定あり」とだけ表示されます。
settings-calendar-notify = 会議の前に通知
settings-calendar-notify-detail = 予定に設定された通知の時刻、なければ開始の10分前に通知します。

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = カレンダー画面のキー操作

## The sample calendar's calendars

calendar-sample-team = チーム
calendar-sample-launches = リリース
calendar-sample-studio = スタジオ
calendar-sample-personal = プライベート
calendar-sample-holidays = 祝日

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = 新規カレンダー
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = 新規カレンダー…
calendar-delete-calendar-menu = 削除…
# For screen readers: what that menu is about.
calendar-menu-a11y = カレンダー
calendar-new-calendar-name = カレンダーの名前
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = { $service }の{ $account }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = 別のアカウントを接続…
calendar-name-too-long = { $service }で使えるのは{ $n }文字までです。
calendar-delete-calendar-title = カレンダー「{ $name }」を削除しますか？
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = { $service }の{ $account }から、すべての予定とともに完全に削除されます。共有している全員のカレンダーからもなくなります。
calendar-delete-calendar = カレンダーを削除
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = カレンダー「{ $name }」を追加しました
calendar-list-deleted = カレンダー「{ $name }」を削除しました
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = カレンダー「{ $name }」は追加されませんでした。
calendar-not-deleted = カレンダー「{ $name }」は削除されませんでした。
calendar-name-taken = このアカウントには同じ名前のカレンダーがすでにあります。
calendar-not-allowed = { $service }では許可されていません。
# The notice's button is “Sign in again”.
calendar-allow-again = 許可するには{ $service }にもう一度サインインしてから、やり直してください。
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = カレンダー一覧
settings-calendar-main = アカウントのメインカレンダーのため、削除できません。
settings-calendar-not-yours = 削除できるのは所有者だけです。
