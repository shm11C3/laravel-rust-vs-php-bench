# Taskboard 実装契約

[SPEC.md](SPEC.md) を、Rust 版と PHP 版で同じ挙動にするための取り決めです。URL、ページ名、props、入力ルール、権限、リダイレクト先をここに固定します。両方の実装はこの契約に従い、React ページは共通のものを使います。

## 共通の約束

### 配置

| | Rust | PHP |
|---|---|---|
| アプリ | `apps/taskboard/rust`（パッケージ名 `taskboard`、ライブラリ名 `app`） | `apps/taskboard/php` |
| ページ | `apps/taskboard/rust/resources/js/pages`（正本） | `resources/js/pages` は Rust 側への相対シンボリックリンク |
| DB | `taskboard`（テストも同じ設定。並列テスト用 DB はフレームワークが作る） | テスト用 `taskboard_php_test` |
| 単体テスト | `#[cfg(test)] mod tests;` で別ファイル `tests.rs` に置く（行数の集計から外すため） | `tests/Unit` |
| フィーチャーテスト | 1つのテストバイナリ `tests/feature/main.rs` + サブモジュール | `tests/Feature` |

行数は、テストを除き空行を除いて数えます。Rust は `src/`（`tests.rs` を除く）、`database/`、`resources/views/` が対象です。PHP は `app/`、`database/`、`routes/`、`resources/views/` が対象です。どちらも1万行以上にします。

### 認証と権限

- **認証ルート:**
  - `GET /login`（`Auth/Login`）、`POST /login` {email, password, remember?} → `/dashboard`
  - `POST /logout` → `/login`
  - `GET /register`（`Auth/Register`）、`POST /register` {name, email, password, password_confirmation, timezone?} → `/dashboard`
  - `GET /` → `/dashboard`
- **ログインしていない場合:** 認証必須のルートは `/login` へリダイレクトします。フレームワークの既定の挙動が違う場合は、その挙動を各テストで確認し、README に差を書きます。
- **存在を知らせない場合は 404:** 次のときは 404 を返します。
  - 他の組織のレコード
  - 閲覧できない private プロジェクト（とその配下）
  - 他人の通知や保存フィルタ
- **役割が足りない場合は 403:** 組織のメンバーだが役割が足りないときです。
- **アーカイブ済みプロジェクト:** 閲覧のみです。プロジェクト配下の作成・更新・削除は 403 を返します。アーカイブの解除だけは除きます。

役割の判定は次のとおりです。

| 判定 | 条件 |
|---|---|
| 組織を見る | その組織のメンバーシップがある（guest を含む） |
| 組織を管理する | admin 以上 |
| プロジェクトを見る | visibility=organization なら組織のメンバー全員。private なら ProjectMember か admin 以上 |
| プロジェクトを管理する（編集・削除・アーカイブ・参加者・列） | admin 以上、またはプロジェクトのリード |
| タスクを書く（作成・更新・移動・担当・完了・サブタスク・チェックリスト・ラベル・作業時間・添付・ラベル管理・エクスポート） | プロジェクトを見られる member 以上 |
| コメント・ウォッチ | プロジェクトを見られる全員（guest を含む） |

### 応答

- **入力エラー:** Inertia の標準の挙動に従います。直前のページへリダイレクトし、`errors` に下記のフィールド名を入れます。処理中に見つかったエラー（例: 最後の owner を外す）も、同じ形で返します。
- **成功時:** 表に書いた先へリダイレクトし、`flash.success` にメッセージを入れます。
- **共有 props:**
  - `auth.user`: {id, name, email, timezone} または null
  - `flash`: {success}
  - `unread_notifications`: 整数
- **JSON:**
  - キーは snake_case にします。
  - モデルは全列を出します。ただし、User の password と remember_token、Webhook の secret、Invitation の token は出しません。
  - 日時は ISO 8601、日付は `YYYY-MM-DD`、列挙値は小文字の文字列にします。
  - Task には `key`（例: `"WEB-12"`）を付けます。
- **ページネーション:** Laravel 形式（`data`, `current_page`, `last_page`, `per_page`, `total`, `links` …）です。1ページの件数は、タスク 25、活動 30、通知 30 です。
- **「今日」の基準:** ユーザーの timezone です（既定は UTC）。

### 主な JSON の形

- `UserRef` = {id, name}
- `LabelRef` = {id, name, color}
- `TaskSummary` = {id, number, key, title, priority, column_id, assignee: UserRef|null, due_on, position, completed_at, parent_id, labels: LabelRef[], subtasks_count, comments_count}

## エンドポイント

表の「→」はリダイレクト先です。「権限」は上の判定表の名前です。

### 組織

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations | `Organizations/Index` {organizations: [org + role]} | | ログイン |
| GET /organizations/create | `Organizations/Create` {} | | ログイン |
| POST /organizations | → /organizations/{id} | name 必須・100字以内。plan は free/team/business（省略時 free） | ログイン。作成者が owner |
| GET /organizations/{organization} | `Organizations/Show` {organization, role, projects: [見られるプロジェクト + open_tasks_count], members_count} | | 組織を見る |
| GET /organizations/{organization}/edit | `Organizations/Edit` {organization} | | 組織を管理する |
| PUT /organizations/{organization} | → /organizations/{id} | name 必須・100字以内、plan 必須 | 組織を管理する |
| DELETE /organizations/{organization} | → /organizations | | owner |

slug は name を小文字にし、英数字以外を `-` に置き換えて、前後の `-` を除いたものです。空なら `org` にします。重複する場合は `-2`, `-3` … を付けます。更新では slug を変えません。

### メンバーシップと招待

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations/{organization}/memberships | `Memberships/Index` {organization, memberships: [{id, role, user: {id, name, email}, created_at}], can_manage} | | 組織を見る |
| PUT /memberships/{membership} | → /organizations/{o}/memberships | role 必須（owner/admin/member/guest）。最後の owner を降格したら `role` エラー | 組織を管理する。owner への昇格と owner の降格は owner のみ（それ以外は 403） |
| DELETE /memberships/{membership} | → /organizations/{o}/memberships（自分が抜けた場合は /organizations） | 最後の owner なら `membership` エラー | 組織を管理する、または本人。owner を外せるのは owner のみ |
| GET /organizations/{organization}/invitations | `Invitations/Index` {organization, invitations: [未承諾かつ期限内 {id, email, role, expires_at, inviter: UserRef}]} | | 組織を管理する |
| POST /organizations/{organization}/invitations | → /organizations/{o}/invitations | email 必須・メール形式・255字以内。すでにメンバーなら `email` エラー。role 必須（admin/member/guest）。同じ email の未承諾の招待は置き換える | 組織を管理する |
| DELETE /invitations/{invitation} | → /organizations/{o}/invitations | | 組織を管理する |
| GET /invitations/{token} | `Invitations/Show` {invitation: {email, role, expires_at, organization: {id, name}}} | トークンが無効なら 404 | ログイン |
| POST /invitation-acceptances | → /organizations/{o} | token 必須。無効・期限切れ・承諾済み・メールが違う（大文字小文字は無視）・すでにメンバーのときは `token` エラー | ログイン |

メンバーシップを削除したときは、その組織のプロジェクトの ProjectMember も削除します。招待のトークンはランダムな40字で、有効期限は7日です。招待時に `InvitationMail` を送ります。承諾すると MemberJoined が起きます。

### プロジェクト

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations/{organization}/projects | `Projects/Index` {organization, projects: [project + open_tasks_count + lead: UserRef\|null], archived: bool} | クエリ `archived=1` でアーカイブ済みを表示 | 組織を見る（見られるものだけ） |
| GET /organizations/{organization}/projects/create | `Projects/Create` {organization, members: UserRef[]} | | 組織の member 以上 |
| POST /organizations/{organization}/projects | → /projects/{id} | key 必須。大文字にしてから `^[A-Z]{2,6}$`、組織内で一意。name 必須・100字以内。description は null 可・5000字以内。visibility 必須（organization/private）。lead_id は null 可で、組織の guest 以外のメンバー | 組織の member 以上 |
| GET /projects/{project} | `Projects/Show` {project (+ organization: {id, name}), columns: [{id, name, position, wip_limit, is_done, tasks: TaskSummary[]}], labels: LabelRef[], members: UserRef[], can: {update, manage}} | | プロジェクトを見る |
| GET /projects/{project}/edit | `Projects/Edit` {project, members: UserRef[]} | | プロジェクトを管理する |
| PUT /projects/{project} | → /projects/{id} | name、description、visibility、lead_id（key は変更不可） | プロジェクトを管理する |
| DELETE /projects/{project} | → /organizations/{o}/projects | | 組織を管理する |
| POST /projects/{project}/archive | → /projects/{id} | archived_at を設定（アーカイブ済みなら何もしない） | プロジェクトを管理する |
| DELETE /projects/{project}/archive | → /projects/{id} | archived_at を null に | プロジェクトを管理する |
| GET /projects/{project}/members | `ProjectMembers/Index` {project, members: [{id, user: {id, name, email}}], candidates: UserRef[]} | | プロジェクトを見る |
| POST /projects/{project}/members | → /projects/{p}/members | user_id 必須。組織のメンバーで、未参加であること（`user_id` エラー） | プロジェクトを管理する |
| DELETE /project-members/{project_member} | → /projects/{p}/members | | プロジェクトを管理する |

プロジェクトを作ると、次の3列を作ります。

- 「To Do」（position 0）
- 「In Progress」（position 1）
- 「Done」（position 2、is_done=true）

next_task_number は1から始めます。lead_id が空なら作成者をリードにします。private の場合は、作成者を ProjectMember に入れます。

### 列とラベル

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| POST /projects/{project}/columns | → /projects/{p} | name 必須・50字以内。wip_limit は null 可・1〜999の整数。is_done は真偽値。position は末尾 | プロジェクトを管理する |
| PUT /columns/{column} | → /projects/{p} | 同上 | プロジェクトを管理する |
| DELETE /columns/{column} | → /projects/{p} | タスクが残っていれば `column` エラー。削除後に position を詰める | プロジェクトを管理する |
| PUT /columns/{column}/position | → /projects/{p} | position 必須・0以上の整数（範囲外は末尾）。全列を0から振り直す | プロジェクトを管理する |
| GET /projects/{project}/labels | `Labels/Index` {project, labels: [label + tasks_count]} | | プロジェクトを見る |
| POST /projects/{project}/labels | → /projects/{p}/labels | name 必須・30字以内・プロジェクト内で一意。color 必須・`^#[0-9A-Fa-f]{6}$` | タスクを書く |
| PUT /labels/{label} | → /projects/{p}/labels | 同上 | タスクを書く |
| DELETE /labels/{label} | → /projects/{p}/labels | | タスクを書く |

### タスク

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /projects/{project}/tasks | `Tasks/Index` {project, tasks: Paginated<TaskSummary>, filters, members, labels, saved_filters（自分のもの）} | クエリ: assignee（ユーザー ID, `me`, `none`）、label（ID）、priority、due（overdue/today/week/none）、q（タイトルと説明の部分一致、大文字小文字を無視）、status（open/done/all、既定 open）、page。並びは number の降順 | プロジェクトを見る |
| GET /projects/{project}/tasks/create | `Tasks/Create` {project, columns, members, labels} | | タスクを書く |
| POST /projects/{project}/tasks | → /tasks/{id} | 下記 | タスクを書く |
| GET /tasks/{task} | `Tasks/Show` 下記 | | プロジェクトを見る |
| GET /tasks/{task}/edit | `Tasks/Edit` {task, project, members, labels} | | タスクを書く |
| PUT /tasks/{task} | → /tasks/{id} | title、description、priority、due_on、estimate_minutes、recurrence（作成と同じ規則）。列と担当者は変えない | タスクを書く |
| DELETE /tasks/{task} | → /projects/{p} | サブタスクも削除。元の列の position を詰める | タスクを書く |
| POST /tasks/{task}/move | → /projects/{p} | column_id 必須・同じプロジェクトの列。position は null 可・0以上（省略時は末尾）。WIP を超えるなら `column_id` エラー | タスクを書く |
| PUT /tasks/{task}/assignment | → /tasks/{t} | assignee_id は null 可。組織の guest 以外のメンバーで、プロジェクトを見られること（`assignee_id` エラー） | タスクを書く |
| POST /tasks/{task}/completion | → /tasks/{t} | 完了済みなら何もしない | タスクを書く |
| DELETE /tasks/{task}/completion | → /tasks/{t} | | タスクを書く |
| POST /tasks/{task}/subtasks | → /tasks/{t} | title 必須・200字以内。親がサブタスクなら `parent` エラー | タスクを書く |
| POST /tasks/{task}/checklist-items | → /tasks/{t} | body 必須・500字以内。position は末尾 | タスクを書く |
| PUT /checklist-items/{checklist_item} | → /tasks/{t} | body（任意・500字以内）、is_done（任意・真偽値） | タスクを書く |
| DELETE /checklist-items/{checklist_item} | → /tasks/{t} | | タスクを書く |
| PUT /tasks/{task}/labels | → /tasks/{t} | label_ids は配列（空でもよい）。すべて同じプロジェクトのラベル（`label_ids` エラー）。付け替えたら活動ログに記録 | タスクを書く |

タスク作成の入力は次のとおりです。

| 項目 | 規則 |
|---|---|
| title | 必須・200字以内 |
| description | null 可・20000字以内 |
| column_id | null 可（既定は position 最小の列）。同じプロジェクトの列 |
| priority | none/low/medium/high/urgent（既定 none） |
| assignee_id | 割り当てと同じ規則 |
| due_on | null 可・日付 |
| estimate_minutes | null 可・1〜100000 |
| recurrence | none/daily/weekly/monthly（既定 none） |
| label_ids | 任意。プロジェクトのラベル |

作成時のエラー: 列の WIP を超えるなら `column_id` エラーにします。

作成時には次の順で処理します。

1. 番号を採番する
2. 列の末尾に置く
3. reporter を自分にし、自分をウォッチャーにする
4. TaskCreated を起こす
5. 担当者が自分以外なら TaskAssigned も起こす

`Tasks/Show` の props は次のとおりです。

| キー | 内容 |
|---|---|
| task | TaskSummary に次を加えたもの: description, estimate_minutes, recurrence, reporter: UserRef, parent: {id, key, title}\|null, column: {id, name} |
| project | {id, key, name, organization_id, archived_at} |
| subtasks | TaskSummary[] |
| checklist_items | |
| comments | [{id, body, user: UserRef, edited_at, created_at, can_edit}] |
| attachments | [{id, filename, mime, size, user: UserRef, created_at, can_delete}] |
| time_total_minutes | |
| watchers | UserRef[] |
| is_watching | |
| labels | プロジェクトの全ラベル |
| columns | |
| members | |
| activities | このタスクの新しい順20件 |
| can | {update, comment} |

### コメント・添付・作業時間・ウォッチ

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| POST /tasks/{task}/comments | → /tasks/{t} | body 必須・10000字以内 | コメント |
| PUT /comments/{comment} | → /tasks/{t} | body 必須。edited_at を設定し、メンションを同期（新しくメンションされた人に通知） | 作成者か組織の admin 以上（それ以外は 403） |
| DELETE /comments/{comment} | → /tasks/{t} | | 同上 |
| POST /tasks/{task}/attachments | → /tasks/{t} | file 必須・10 MB（10240 KB）以内。保存先は `attachments/{task_id}/{ランダム}-{元のファイル名}`（local ディスク） | タスクを書く |
| GET /attachments/{attachment} | ファイルのダウンロード（Content-Disposition: attachment） | | プロジェクトを見る |
| DELETE /attachments/{attachment} | → /tasks/{t} | ファイルも削除 | アップロードした本人か組織の admin 以上 |
| GET /tasks/{task}/time-entries | `TimeEntries/Index` {task: TaskSummary, entries: [{id, spent_on, minutes, note, user: UserRef, can_delete}], total_minutes} | | プロジェクトを見る |
| POST /tasks/{task}/time-entries | → /tasks/{t}/time-entries | spent_on 必須・日付。minutes 必須・1〜1440の整数。note は null 可・500字以内 | タスクを書く |
| DELETE /time-entries/{time_entry} | → /tasks/{t}/time-entries | | 記録した本人か組織の admin 以上 |
| POST /tasks/{task}/watcher | → /tasks/{t} | 自分をウォッチ（重複しない） | コメント |
| DELETE /tasks/{task}/watcher | → /tasks/{t} | 自分のウォッチを解除 | コメント |

メンションは次の手順で決めます。

1. 本文から `@([A-Za-z0-9_.\-]+)` を抜き出す
2. 組織のメンバーの name から空白を除き、大文字小文字を無視して比べる
3. 作成者を除き、重複を除く

通知は次のように送ります。

- メンションされた人には、通知（kind `mentioned`）と `MentionedMail` を送ります。
- ウォッチャーには通知（kind `commented`）を送ります。作成者とメンションされた人は除きます。
- 作成者は自動でウォッチャーになります。
- コメント時には CommentPosted を起こします。

### 通知・活動・フィルタ・レポート・エクスポート

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /notifications | `Notifications/Index` {notifications: Paginated<{id, kind, data, read_at, created_at, task: {id, key, title}\|null}>} 未読を先頭に、次に新しい順 | | ログイン |
| POST /notification-reads | → /notifications | notification_id は null 可。指定すればその1件を既読（他人のものは 404）。省略すれば自分の未読をすべて既読 | ログイン |
| DELETE /notification-reads/{notification} | → /notifications | 未読に戻す（他人のものは 404） | ログイン |
| GET /projects/{project}/activities | `Activities/Index` {project, activities: Paginated<{id, kind, properties, created_at, user: UserRef, task: {id, key, title}\|null}>} 新しい順 | | プロジェクトを見る |
| GET /projects/{project}/saved-filters | `SavedFilters/Index` {project, saved_filters（自分のもの）} | | プロジェクトを見る |
| POST /projects/{project}/saved-filters | → /projects/{p}/saved-filters | name 必須・50字以内・自分とプロジェクトの組で一意。filters 必須のオブジェクト。キーはタスク一覧のクエリと同じもののみ | プロジェクトを見る |
| DELETE /saved-filters/{saved_filter} | → /projects/{p}/saved-filters | 他人のものは 404 | 本人 |
| GET /projects/{project}/time-report | `TimeReports/Show` 下記 | クエリ from, to（日付）。既定は今日を含む直近28日。to が from より前なら `to` エラー、366日を超えたら `to` エラー | プロジェクトを見る member 以上 |
| POST /projects/{project}/exports | → /projects/{p}/tasks | status（open/done/all、既定 all）。ExportTasks をキューに入れる | タスクを書く |

`TimeReports/Show` の props:

- {project, from, to, total: {minutes, formatted}}
- by_user: [{user: UserRef, minutes, formatted}]
- by_label: [{label: LabelRef|null, minutes, formatted}]
- by_week: [{week_start, minutes, formatted}]

集計の規則:

- formatted は `"12h 30m"` の形です（0分は `"0h 0m"`）。
- ラベルが複数あるタスクの作業時間は、各ラベルに数えます。ラベルがないものは label=null にまとめます。
- 週は月曜始まりです。期間に含まれる週は、0分でもすべて出します。
- 並びは、ユーザーとラベルが分の降順、週が日付の昇順です。

ExportTasks の CSV:

- 保存先は `exports/{KEY}-{YYYYMMDDHHMMSS}.csv` です。
- 列は key, title, column, priority, assignee, due_on, estimate_minutes, completed_at, labels（`;` 区切り）です。1行目は見出しです。
- 作成後に依頼者へ `ExportReadyMail` を送ります。

### 自動化ルールと Webhook

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations/{organization}/automation-rules | `AutomationRules/Index` {organization, rules: [rule + project: {id, name}], projects: [{id, name, columns, labels}], members: UserRef[]} | | 組織を管理する |
| POST /organizations/{organization}/automation-rules | → /organizations/{o}/automation-rules | 下記 | 組織を管理する |
| PUT /automation-rules/{automation_rule} | 同上 | 下記 | 組織を管理する |
| DELETE /automation-rules/{automation_rule} | 同上 | | 組織を管理する |
| GET /organizations/{organization}/webhooks | `Webhooks/Index` {organization, webhooks: [webhook（secret なし）+ recent_deliveries（最新5件）]} | | 組織を管理する |
| POST /organizations/{organization}/webhooks | → /organizations/{o}/webhooks | url 必須・http/https・2000字以内。events 必須・1件以上（下記のイベント名）。enabled は真偽値。secret はランダムな32バイトの16進 | 組織を管理する |
| PUT /webhooks/{webhook} | 同上 | url、events、enabled、rotate_secret（真偽値） | 組織を管理する |
| DELETE /webhooks/{webhook} | 同上 | | 組織を管理する |

自動化ルールの入力:

- project_id: 必須。組織のプロジェクト
- name: 必須・100字以内
- trigger: task_created/task_moved/task_completed/due_soon
- conditions: 配列。各要素は {field, operator, value}
  - field: priority/label/column/assignee
  - operator: is/is_not/is_set/is_not_set
- actions: 1件以上の配列。各要素は {type, value}
  - type: set_assignee/add_label/set_priority/move_to_column/post_comment
- enabled: 真偽値

value の検証（違反は `conditions.N.value` や `actions.N.value` のエラー）:

- priority は有効な値
- label と column はそのプロジェクトのもの
- assignee は組織のメンバー（null 可）
- post_comment は1〜1000字

Webhook のイベント名: `task.created`, `task.updated`, `task.moved`, `task.assigned`, `task.completed`, `comment.posted`, `attachment.uploaded`, `member.joined`

### ダッシュボード

| メソッドと URL | ページ | 権限 |
|---|---|---|
| GET /dashboard | `Dashboard` 下記 | ログイン |

`Dashboard` の props:

| キー | 内容 |
|---|---|
| assigned | 自分の担当で未完了のもの。due_on の昇順（null は最後）で最大20件。TaskSummary + project: {id, key, name} |
| overdue | 担当・未完了で due_on < 今日 |
| due_this_week | 担当・未完了で、今日 ≤ due_on ≤ 今週の日曜 |
| notifications | 最新5件 |
| organizations | [{id, name, role}] |

## ドメインロジックの詳細

- **採番:** プロジェクトの行をロック（`FOR UPDATE`）して next_task_number を読み、1増やします。トランザクション内で行います。
- **並び順:** 移動元と移動先の列で、position を0から振り直します。同じ列内の移動も同じです。
- **WIP:** 違う列へ移るとき、移動先の wip_limit が null でなく、移動先の未完了タスク数が wip_limit 以上なら拒否します。
- **完了:**
  - completed_at を設定します。done の列にいなければ、最初の done 列の末尾へ移します。
  - 繰り返しタスクは、次回分を作ります。title、description、priority、assignee、labels、recurrence、estimate を引き継ぎ、最初の非 done 列に置きます。
  - due_on がなければ、今日を基準に次回期限を決めます。
  - TaskCompleted を起こします。
- **再開:** completed_at を null にし、done 列にいれば最初の非 done 列の末尾へ移します。
- **done の列への移動:** 完了と同じ処理をします。done の列から出たら再開扱いです。
- **次回期限:**
  - daily は+1日、weekly は+7日です。
  - monthly は翌月の同じ日です。存在しない日は月末に丸めます。
  - 元の日が月末なら、翌月の月末にします（例: 4/30 → 5/31、1/31 → 2/28 または 2/29）。
- **自動化:**
  - 有効で、同じプロジェクトかつトリガーが一致するルールを、id 順に評価します。
  - 条件はすべて満たす必要があります（AND）。
    - priority は値の比較です。
    - label は「そのラベルが付いているか」です。
    - column は列 ID の比較です。
    - assignee は、is/is_not がユーザー ID の比較、is_set/is_not_set が有無です。
  - アクションは順に実行します。
    - move_to_column は WIP を無視します。
    - post_comment は、きっかけを作ったユーザーの名前で投稿します。
  - アクションが起こした task_moved / task_completed は、1段だけさらにルールを起動します。その先は起動しません。
  - due_soon は、毎朝のリマインドで翌日期限のタスクに対して評価します。
- **活動ログの kind と properties:**
  - task_created
  - task_updated {changes: {項目: [前, 後]}}
  - task_moved {from_column, to_column}
  - task_assigned {from, to}（ユーザー ID か null）
  - task_completed
  - task_reopened
  - comment_posted {comment_id}
  - attachment_uploaded {attachment_id, filename}
  - member_joined
- **通知の kind と data:**
  - kind は task_assigned / mentioned / commented / due_soon です。
  - data は {task_key, task_title, actor_name, excerpt?} です。
- **Webhook の配信:**
  - 本文は `{"event", "occurred_at", "data"}` で、data はタスクやコメントの JSON です。
  - ヘッダ `X-Taskboard-Signature: sha256=<本文の HMAC-SHA256 の16進>` を付けます。
  - DeliverWebhook はタイムアウト10秒で、最大3回試します。試行ごとに WebhookDelivery を記録します。
  - 2xx を成功とし、成功したら last_delivered_at を更新します。
  - 配信先は、組織の有効な Webhook のうち events にそのイベントを含むものです。
- **スケジュール（UTC）:**
  - **毎日 08:00 に SendDueReminders:** 未完了で担当者がいて、due_on が明日のタスクが対象です。通知（due_soon）と `DueReminderMail` を送り、due_soon のルールを評価します。
  - **毎週月曜 08:00 にダイジェスト:** 先週（月〜日）に作業時間があるユーザーへ `WeeklyDigestMail` を送ります。内容は合計とプロジェクト別の合計です。
- **メール:** `InvitationMail`, `TaskAssignedMail`, `MentionedMail`, `DueReminderMail`, `WeeklyDigestMail`, `ExportReadyMail`

## テスト

- **フィーチャーテスト:** エンドポイントごとに、未ログイン、権限なし（403/404）、入力エラー、正常系を確認します。キュー・メール・HTTP はフェイクを使います。
- **単体テスト（DB なし）:** 次の純粋な関数をテストします。
  - slug 生成
  - 並び替え
  - WIP 判定
  - 次回期限
  - 自動化の条件評価
  - メンション抽出
  - 作業時間の集計と書式
  - 週の区切り
  - Webhook 署名
  - CSV 行の生成

## ページ側の取り決め（共通ページの実装に合わせたもの）

- **リクエスト:** ページは型付きの JSON で送ります。
  - ID と数値は JSON の数値、真偽値は `true`/`false`、空の任意項目は `null` です（`""` や `"on"` は送りません）。
  - multipart になるのは添付のアップロード（`file`）だけです。
  - `PUT /tasks/{id}/labels` では空配列 `{label_ids: []}` も受け付けます。
- **flash:** ページはページレベルの `flash`（`inertia::flash` / `Inertia::flash`）を読み、なければ `props.flash.success` を読みます。どちらで渡してもかまいません。
- **`Invitations/Show`:** ページは URL の最後の区切りからトークンを読み、`{token}` を POST します。
- **`filters`（Tasks/Index と SavedFilter）:** 平らなオブジェクトです。キーは assignee, label, priority, due, q, status のみで、値は文字列です（例: `{"assignee":"me","label":"3"}`）。
- **最低限必要なキー:**
  - `columns`（Tasks/Create, Tasks/Show, AutomationRules の projects[].columns）は {id, name} があればよいです。
  - `checklist_items` は {id, task_id, body, is_done, position} です。
  - Dashboard の overdue と due_this_week は assigned と同じ形、notifications は Notifications/Index の要素と同じ形です。
  - プロジェクト配下のページの `project` には、少なくとも {id, key, name, organization_id, archived_at, visibility} が要ります。
  - Tasks/Edit の `task` は Tasks/Show と同じ項目を持ちます。
- **活動ログ:** task_moved の from_column / to_column は列 ID でも列名でもかまいません。`user` は null でもかまいません。
- **`can`:** Projects/Show の `can.update` は「タスクを書く」、`can.manage` は「プロジェクトを管理する」です。
- **PHP でページをビルドする場合:**
  - Tailwind の `@source` に Rust 側の `resources/js` を加えます。
  - Vite の `resolve.dedupe` に `react`, `react-dom`, `@inertiajs/react` を入れます。
  - テストには不要です。

## 拡張（第4段階）

両方の実装を1万行以上にするために、実際のタスク管理アプリにある7つの機能を足します。上の共通の約束（権限、404/403、入力エラー、JSON の形）は、ここでもすべて同じです。

### 追加するテーブル

| モデル | 主な列 |
|---|---|
| Milestone | project_id, name, description, starts_on, due_on, closed_at |
| TaskDependency | task_id, blocked_by_id（一意の組。同じプロジェクトのタスク同士） |
| ApiToken | user_id, name, token_hash（SHA-256 の16進、一意）, abilities（JSON 配列: read/write）, last_used_at, expires_at |
| TaskTemplate | project_id, name, title, description, priority, estimate_minutes, label_ids（JSON）, checklist（JSON の文字列配列） |

tasks には milestone_id（null 可）を足します。

### A. マイルストーン

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /projects/{project}/milestones | `Milestones/Index` {project, milestones: [milestone + progress {total, done, percent}]} | 未完了（closed_at null）が先、次に due_on の昇順 | プロジェクトを見る |
| POST /projects/{project}/milestones | → /projects/{p}/milestones | name 必須・100字以内・プロジェクト内で一意。description は null 可・2000字以内。starts_on と due_on は null 可の日付で、両方あるなら due_on ≥ starts_on（`due_on` エラー） | タスクを書く |
| GET /milestones/{milestone} | `Milestones/Show` {project, milestone (+ progress), tasks: TaskSummary[], burndown: [{date, remaining}]} | | プロジェクトを見る |
| PUT /milestones/{milestone} | → /milestones/{m} | 作成と同じ | タスクを書く |
| DELETE /milestones/{milestone} | → /projects/{p}/milestones | タスクの milestone_id は null にする | タスクを書く |
| POST /milestones/{milestone}/closure | → /milestones/{m} | closed_at を設定 | タスクを書く |
| DELETE /milestones/{milestone}/closure | → /milestones/{m} | closed_at を null に | タスクを書く |

- タスクの作成と更新は milestone_id（null 可、同じプロジェクトのもの。違えば `milestone_id` エラー）を受け付けます。
- TaskSummary に `milestone_id` を足します。
- Tasks/Create・Tasks/Edit・Tasks/Show の props に `milestones: [{id, name}]`（未完了のもの）を足します。
- **進捗:** total はマイルストーンのタスク数、done はそのうち完了したものです。percent は done/total×100 を四捨五入した整数で、0件なら0です。
- **バーンダウン:**
  - 期間は starts_on（null なら最初のタスクの作成日、タスクもなければ今日）から、min(due_on, 今日)（due_on が null なら今日）までです。
  - 各日について、その日の終わり（ユーザーの timezone）の時点で未完了のタスク数を出します。そのとき作成済みで、completed_at がないかその日より後のものです。
  - 期間が逆転したら空配列です。純粋な関数にして単体テストします。

### B. タスクの依存関係

| メソッドと URL | → | 入力と検証 | 権限 |
|---|---|---|---|
| POST /tasks/{task}/dependencies | → /tasks/{t} | blocked_by_id 必須。同じプロジェクトのタスクで、自分自身でなく、重複がなく、循環を作らないこと（いずれも `blocked_by_id` エラー） | タスクを書く |
| DELETE /task-dependencies/{task_dependency} | → /tasks/{t} | | タスクを書く |

- 未完了のブロッカーがあるタスクは完了できません。
  - 完了エンドポイントでは `task` エラーになります。
  - done の列への移動では `column_id` エラーになります。
  - 自動化の move_to_column では、その移動を飛ばします。
- Tasks/Show の props に次を足します。
  - `blocked_by: [{id（依存の id）, task: {id, key, title, completed_at}}]`
  - `blocking: [同じ形]`
- 循環の判定（グラフの到達可能性）は純粋な関数にして単体テストします。

### C. 個人アクセストークンと JSON API

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /settings/tokens | `Tokens/Index` {tokens: [{id, name, abilities, last_used_at, expires_at, created_at}]} | | ログイン |
| POST /settings/tokens | → /settings/tokens | name 必須・50字以内。abilities 必須・1件以上（read/write）。expires_in_days は null 可・1〜365 | ログイン |
| DELETE /settings/tokens/{token} | → /settings/tokens | 他人のものは 404 | ログイン |

- トークンの平文は `tb_` に続くランダムな40字です。作成直後に一度だけ、flash の `token` で返します（ページは `flash.token` か `props.flash.token` を読みます）。保存するのは SHA-256 だけです。

API は `Authorization: Bearer <token>` で認証します。

- 応答は JSON です。単体は `{data: ...}`、一覧は Laravel のページネーション形式です。
- **失敗時の応答:**

  | 状況 | 応答 |
  |---|---|
  | トークンがない・無効・期限切れ | 401 `{message}` |
  | 能力が足りない（書き込みに write がない） | 403 |
  | 見えないもの | 404 |
  | 入力エラー | 422 `{message, errors: {項目: [メッセージ]}}` |
  | 1トークンあたり毎分60回を超えた | 429 |

- 成功したリクエストのたびに last_used_at を更新します。

| メソッドと URL | 能力 | 内容 |
|---|---|---|
| GET /api/v1/projects | read | 見られるプロジェクト（全組織、アーカイブ済みを除く）。25件ずつ |
| GET /api/v1/projects/{project} | read | プロジェクト + columns + labels |
| GET /api/v1/projects/{project}/tasks | read | Web の一覧と同じフィルタ。TaskSummary |
| POST /api/v1/projects/{project}/tasks | write | Web の作成と同じ入力と規則。201 で TaskSummary |
| GET /api/v1/tasks/{task} | read | Tasks/Show の task と同じ形 |
| PATCH /api/v1/tasks/{task} | write | 送った項目だけ更新（Web の更新の項目） |
| DELETE /api/v1/tasks/{task} | write | 204 |
| POST /api/v1/tasks/{task}/comments | write | body。201 で {id, body, user, created_at} |
| GET /api/v1/tasks/{task}/time-entries | read | 作業時間の一覧と合計 |
| POST /api/v1/tasks/{task}/time-entries | write | Web と同じ入力。201 |

権限は Web と同じ判定を使います（トークンの持ち主として判定します）。

### D. CSV インポート

| メソッドと URL | → | 入力と検証 | 権限 |
|---|---|---|---|
| POST /projects/{project}/imports | → /projects/{p}/tasks | file 必須・2 MB 以内・拡張子 csv か txt。ImportTasks をキューに入れる | タスクを書く |

ImportTasks の処理:

- 1行目は見出しで、列名で読みます。順番は自由で、知らない列は無視します。
  - 列名: title（必須）, description, priority, assignee_email, due_on, estimate_minutes, labels（`;` 区切りのラベル名）
- 各行を検証し、正しい行だけタスクを作ります。最初の列に、作成と同じ処理（採番・イベント）で置きます。
  - 存在しないラベル名は、そのプロジェクトに色 `#64748B` で作ります。
  - assignee_email は割り当てられるユーザーであることが必要です。
- 終わったら依頼者に `ImportFinishedMail` を送ります。内容は作成件数と、エラーの行番号・メッセージです。
- 行の解析と検証は純粋な関数にして単体テストします。

### E. プランの上限

| プラン | プロジェクト（アーカイブ済みを除く） | メンバー（メンバーシップ + 未承諾かつ期限内の招待） |
|---|---:|---:|
| free | 3 | 5 |
| team | 50 | 50 |
| business | 無制限 | 無制限 |

上限に達したときは、次のエラーにします。

| 操作 | エラー |
|---|---|
| プロジェクトの作成 | `plan` エラー |
| アーカイブの解除 | `plan` エラー |
| 招待の作成 | `plan` エラー |
| 招待の承諾 | `token` エラー |

`Organizations/Show` に `usage: {projects, projects_limit, members, members_limit}` を足します（無制限は null）。上限の判定は純粋な関数にします。

### F. タスクテンプレート

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /projects/{project}/templates | `Templates/Index` {project, templates, labels: LabelRef[]} | | プロジェクトを見る |
| POST /projects/{project}/templates | → /projects/{p}/templates | name 必須・50字以内・プロジェクト内で一意。title 必須・200字以内。description は null 可。priority。estimate_minutes は null 可・1〜100000。label_ids はプロジェクトのラベル。checklist は文字列の配列（各500字以内、最大50件） | タスクを書く |
| PUT /templates/{template} | → /projects/{p}/templates | 同上 | タスクを書く |
| DELETE /templates/{template} | → /projects/{p}/templates | | タスクを書く |
| POST /templates/{template}/tasks | → /tasks/{新しい id} | 入力なし。作成と同じ処理でタスクを作り、ラベルとチェックリストを付ける。テンプレートのラベルが削除されていれば飛ばす | タスクを書く |

### G. 組織内検索

| メソッドと URL | ページ | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations/{organization}/search | `Search/Index` {organization, q, tasks: [TaskSummary + project: {id, key, name}], projects: [{id, key, name}], comments: [{id, excerpt, task: {id, key, title}, user: UserRef, created_at}]} | q は2〜100字（範囲外か空なら結果は空配列）。大文字小文字を無視した部分一致 | 組織を見る |

- 見られるプロジェクトだけを対象にします。アーカイブ済みも含めます。
- 一致の対象:
  - タスク: タイトル、説明、または `KEY-番号` の完全一致
  - プロジェクト: name か key
  - コメント: 本文
- 各種類とも最大20件で、新しい順です。
- excerpt は、一致した位置の前後40字です。

### ページ

次の5ページを足します。

- `Milestones/Index`, `Milestones/Show`
- `Tokens/Index`
- `Templates/Index`
- `Search/Index`

既存のページにも足します。

- Tasks/Show: 依存関係、マイルストーン
- Tasks/Create・Edit: milestone_id
- プロジェクトのナビゲーション: マイルストーン、テンプレート、インポート
- 組織のナビゲーション: 検索、プランの使用量
- ユーザーメニュー: トークン

## 拡張（第5段階）

第4段階を足しても Rust 版が1万行に届かない見込みなので、さらに4つの機能を両方の実装に足します。共通の約束は、ここでもすべて同じです。

### 追加するテーブル

| モデル | 主な列 |
|---|---|
| CustomField | project_id, name, kind（text/number/date/select）, options（JSON の文字列配列。select のみ）, required, position |
| CustomFieldValue | task_id, custom_field_id（一意の組）, value（文字列で保存） |
| AuditLog | organization_id, user_id（null 可）, action, subject_type, subject_id, changes（JSON）, ip_address, created_at |
| PasswordResetToken | フレームワークの雛形のテーブルを使う（なければ email, token_hash, created_at） |

users には `email_verified_at` を使います（雛形にあればそれを使います）。

### H. プロフィール、パスワード再設定、メール確認

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /profile | `Profile/Edit` {user: {id, name, email, timezone, email_verified_at}, timezones: string[]} | | ログイン |
| PUT /profile | → /profile | name 必須・100字以内。email 必須・メール形式・一意（自分を除く）。timezone 必須・IANA 名（timezones に含まれるもの）。email を変えたら email_verified_at を null にし、確認メールを送る | ログイン |
| PUT /profile/password | → /profile | current_password 必須・現在のものと一致（`current_password` エラー）。password 必須・8字以上・確認（password_confirmation）と一致 | ログイン |
| DELETE /profile | → /login | password 必須・一致。自分が唯一の owner である組織があれば `password` ではなく `account` エラー。メンバーシップと担当を外し（担当は null）、ユーザーを削除 | ログイン |
| GET /forgot-password | `Auth/ForgotPassword` {} | | ゲスト |
| POST /forgot-password | → /forgot-password | email 必須・メール形式。存在しなくても同じ応答（flash.success）。存在すれば `PasswordResetMail` に `/reset-password/{token}?email=…` を載せる。トークンは60分有効で、保存はハッシュのみ | ゲスト |
| GET /reset-password/{token} | `Auth/ResetPassword` {token, email} | クエリ email | ゲスト |
| POST /reset-password | → /login | token, email, password（8字以上・確認一致）。トークンが無効か期限切れなら `email` エラー。成功したらトークンを削除 | ゲスト |
| POST /email/verification-notification | → 直前のページ | 確認メール `VerifyEmailMail` を送る（署名付き URL） | ログイン |
| GET /email/verify/{id}/{hash} | → /dashboard | 署名付き URL を検証し、email_verified_at を設定。無効なら 403 | ログイン |

- 登録時にも確認メールを送ります。
- 未確認のユーザーは、組織の作成と招待の承諾ができません（403）。
- 共有 props の `auth.user` に `email_verified_at` を足します。

### I. カスタムフィールド

| メソッドと URL | ページ / → | 入力と検証 | 権限 |
|---|---|---|---|
| GET /projects/{project}/custom-fields | `CustomFields/Index` {project, fields} | | プロジェクトを見る |
| POST /projects/{project}/custom-fields | → /projects/{p}/custom-fields | name 必須・50字以内・プロジェクト内で一意。kind 必須。options は select のとき必須・1〜50件・各50字以内・重複なし。select 以外のときは無視。required は真偽値。position は末尾 | プロジェクトを管理する |
| PUT /custom-fields/{custom_field} | → /projects/{p}/custom-fields | name, options, required（kind は変えられない）。select の選択肢を消したら、その値を持つタスクの値を削除 | プロジェクトを管理する |
| DELETE /custom-fields/{custom_field} | → /projects/{p}/custom-fields | 値も削除 | プロジェクトを管理する |
| PUT /tasks/{task}/custom-fields | → /tasks/{t} | `values: {フィールド ID: 値 or null}`。下記の型検証（違反は `values.{id}` エラー）。required のフィールドに null は不可。送らなかったフィールドは変えない | タスクを書く |

値の型検証:

| kind | 受け付ける値 |
|---|---|
| text | 文字列・500字以内 |
| number | 数値（小数可、文字列で保存） |
| date | `YYYY-MM-DD` |
| select | options のいずれか |

- 値が変わったら、TaskUpdated の changes に `custom_fields: {名前: [前, 後]}` として入れます。
- Tasks/Show の props に `custom_fields: [{id, name, kind, options, required, value}]`（position 順）を足します。
- API の task（GET /api/v1/tasks/{task}）にも同じ配列を足します。
- タスク一覧のクエリに `cf[ID]=値`（完全一致）を足し、filters と保存フィルタのキーに `cf.{ID}` を許します。
- Tasks/Index の props に `custom_fields: [{id, name, kind, options}]` を足します。filters には `"cf.3": "値"` の平らなキーで返します。
- `PUT /tasks/{task}/custom-fields` では、ページは変えた項目だけを送ります。
- カスタムフィールドの作成は `{name, kind, options（select 以外は null）, required}`、更新は `{name, options, required}` を受け取ります。
- アカウントを削除すると、そのユーザーが reporter のタスクの reporter_id は null になります。TaskSummary と Tasks/Show の reporter は null になりえます。
- 型の検証は純粋な関数にして単体テストします。

### J. 監査ログ

組織の管理操作を記録します。

| action | いつ | changes |
|---|---|---|
| organization.updated | 組織の更新 | {項目: [前, 後]} |
| membership.role_changed | 役割の変更 | {role: [前, 後], user_id} |
| membership.removed | メンバーシップの削除 | {user_id, role} |
| invitation.created / invitation.revoked | 招待の作成・取り消し | {email, role} |
| project.created / project.deleted / project.archived / project.unarchived | | {key, name} |
| webhook.created / webhook.updated / webhook.deleted / webhook.secret_rotated | | {url} と変わった項目 |
| automation_rule.created / automation_rule.updated / automation_rule.deleted | | {name} と変わった項目 |

- subject_type はモデル名の小文字（organization, membership, invitation, project, webhook, automation_rule）、subject_id はその id です。
- ip_address はリクエストの IP です。

| メソッドと URL | ページ | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations/{organization}/audit-logs | `AuditLogs/Index` {organization, logs: Paginated<{id, action, subject_type, subject_id, changes, ip_address, created_at, user: UserRef\|null}>, filters: {action, user}, actions: string[]} | クエリ action（上の一覧のいずれか）、user（ユーザー ID）、page。新しい順、30件ずつ | 組織を管理する |

### K. ワークロードとサイクルタイムのレポート

| メソッドと URL | ページ | 入力と検証 | 権限 |
|---|---|---|---|
| GET /organizations/{organization}/reports/workload | `Reports/Workload` {organization, rows: [{user: UserRef, open_tasks, overdue_tasks, estimate_minutes, estimate_formatted, projects: [{id, key, name, open_tasks}]}], unassigned: {open_tasks, overdue_tasks}} | | 組織を管理する |
| GET /organizations/{organization}/reports/cycle-time | `Reports/CycleTime` {organization, from, to, project_id, weeks: [{week_start, completed, average_hours, median_hours, p90_hours}], overall: {completed, average_hours, median_hours, p90_hours}, projects: [{id, key, name}]} | クエリ from, to（既定は直近12週、最大366日、エラーは `to`）、project_id（組織のプロジェクト、null 可） | 組織を管理する |

ワークロード:

- 対象は組織の guest 以外のメンバーです。
- 未完了の担当タスクは、アーカイブ済みのプロジェクトを除いて数えます。
- overdue は、担当者の timezone で due_on < 今日のものです。
- estimate は未完了タスクの estimate_minutes の合計で、formatted は作業時間レポートと同じ形です。
- 並びは open_tasks の降順、次に名前です。

サイクルタイム:

- 期間内に完了したタスクの、created_at から completed_at までの時間（時間単位、小数第1位で四捨五入）です。
- 週は completed_at（UTC）で月曜始まりに区切ります。期間に含まれる週は、0件でもすべて出します。0件の週の値は null です。
- 中央値と90パーセンタイルは最近傍順位法です。p90 は ceil(0.9×n) 番目にします。
- 集計は純粋な関数にして単体テストします。

### ページ

次の8ページを足します。

- `Profile/Edit`
- `Auth/ForgotPassword`, `Auth/ResetPassword`
- `CustomFields/Index`
- `AuditLogs/Index`
- `Reports/Workload`, `Reports/CycleTime`

既存のページにも足します。

- ログイン画面: パスワード再設定へのリンク
- 未確認ユーザー: 確認メールの再送ボタン
- Tasks/Show: カスタムフィールドの値を編集
- Tasks/Index: カスタムフィールドで絞り込み
- プロジェクトのナビゲーション: カスタムフィールド
- 組織のナビゲーション: 監査ログ、レポート
- ユーザーメニュー: プロフィール
