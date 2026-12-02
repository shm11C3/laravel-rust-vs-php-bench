# Taskboard 仕様

チーム向けのタスク管理アプリです。Laravel for Rust 版（`apps/taskboard/rust`）と Laravel PHP 版（`apps/taskboard/php`）を、この仕様どおりに同じ機能で実装します。

- 画面は Inertia + React で、両方とも同じページファイルを使います。
- ビルド時間を比べるため、アプリ本体（テストを除く）のコードは、各言語とも空行を除いて1万行以上にします。

## モデル

| モデル | 主な列 | 関係 |
|---|---|---|
| User | name, email, password, timezone, email_verified_at | memberships, assigned tasks, notifications |
| Organization | name, slug（一意）, plan（free/team/business） | memberships, projects, invitations, webhooks, automation rules |
| Membership | organization_id, user_id, role（owner/admin/member/guest） | organization, user |
| Invitation | organization_id, email, role, token（一意）, invited_by_id, expires_at, accepted_at | organization, inviter |
| Project | organization_id, key（英大文字2〜6字、組織内で一意）, name, description, visibility（organization/private）, lead_id, next_task_number, archived_at | columns, tasks, labels, members（private の場合） |
| ProjectMember | project_id, user_id | private プロジェクトに参加できるユーザー |
| Column | project_id, name, position, wip_limit（null 可）, is_done | project, tasks |
| Task | project_id, column_id, number（プロジェクト内の連番）, title, description, priority（none/low/medium/high/urgent）, assignee_id, reporter_id, parent_id（サブタスク）, due_on, estimate_minutes, position, completed_at, recurrence（none/daily/weekly/monthly） | project, column, assignee, reporter, parent, subtasks, labels, comments, attachments, time entries, watchers |
| Label | project_id, name, color（#RRGGBB） | tasks（多対多: task_labels） |
| ChecklistItem | task_id, body, is_done, position | task |
| Comment | task_id, user_id, body, edited_at | task, author, mentions |
| Mention | comment_id, user_id | comment, user |
| Attachment | task_id, user_id, filename, path, mime, size | task, uploader |
| TimeEntry | task_id, user_id, spent_on, minutes, note | task, user |
| Watcher | task_id, user_id（一意の組） | task, user |
| Activity | organization_id, project_id, task_id（null 可）, user_id, kind, properties（JSON） | 各関係 |
| UserNotification | user_id, kind, task_id, data（JSON）, read_at | user, task |
| SavedFilter | user_id, project_id, name, filters（JSON） | user, project |
| AutomationRule | organization_id, project_id, name, trigger（task_created/task_moved/task_completed/due_soon）, conditions（JSON）, actions（JSON）, enabled | organization, project |
| Webhook | organization_id, url, secret, events（JSON 配列）, enabled, last_delivered_at | organization, deliveries |
| WebhookDelivery | webhook_id, event, payload（JSON）, status_code, attempted_at, succeeded | webhook |

## 権限

| 役割 | できること |
|---|---|
| owner | すべて。組織の削除、owner の譲渡 |
| admin | メンバー・招待・Webhook・自動化ルールの管理、すべてのプロジェクトの管理 |
| member | 参加できるプロジェクトでのタスク・コメント・作業時間・ラベルの操作 |
| guest | 参加できるプロジェクトの閲覧とコメントのみ |

- private プロジェクトは ProjectMember に登録されたユーザーと admin 以上だけが見られます。
- 他の組織のレコードには 404 を返します（存在を知らせない）。
- コメントの編集・削除は、作成者と admin 以上だけができます。
- 作業時間の削除は、記録した本人と admin 以上だけができます。

## 画面とエンドポイント（リソース指向）

| リソース | アクション | 補足 |
|---|---|---|
| organizations | index, create, store, show, edit, update, destroy | 作成者が owner になる。slug は name から生成し重複時は連番 |
| organizations.memberships | index, update, destroy | 役割変更。最後の owner は外せない |
| organizations.invitations | index, store, destroy | 招待メールを送る。有効期限7日 |
| invitation_acceptances | store | トークンで参加。期限切れ・使用済みは拒否 |
| organizations.projects | index, create, store | key は大文字化して検証 |
| projects | show, edit, update, destroy | show はボード表示（列ごとのタスク） |
| project_archives | store, destroy | アーカイブと復元 |
| projects.members | index, store, destroy | private プロジェクトの参加者 |
| projects.columns | store, update, destroy | タスクが残る列は削除不可 |
| column_positions | update | 列の並び替え |
| projects.labels | index, store, update, destroy | 色は #RRGGBB |
| projects.tasks | index, create, store | index はフィルタ（担当者・ラベル・優先度・期限・キーワード・完了状態）とページネーション |
| tasks | show, edit, update, destroy | |
| task_moves | store | 列と位置を変更。WIP 制限を超える移動は拒否。is_done の列へ移動したら完了扱い |
| task_assignments | update | 担当者の変更。担当者に通知 |
| task_completions | store, destroy | 完了と再開。繰り返しタスクは完了時に次回分を作成 |
| tasks.subtasks | store | 親タスクと同じ列に作成 |
| tasks.checklist_items | store, update, destroy | |
| tasks.labels | update | ラベルの付け替え（同じプロジェクトのラベルのみ） |
| tasks.comments | store, update, destroy | `@name` でメンション。メンションされた人とウォッチャーに通知 |
| tasks.attachments | store, show, destroy | 10 MB まで。ストレージに保存 |
| tasks.time_entries | index, store, destroy | 1件 1〜1440 分 |
| tasks.watchers | store, destroy | 自分をウォッチ／解除 |
| notifications | index | 未読を先頭に |
| notification_reads | store, destroy | 1件既読、全件既読（destroy で未読に戻す） |
| projects.activities | index | 新しい順、ページネーション |
| projects.saved_filters | index, store, destroy | |
| projects.time_reports | show | 期間内の作業時間を、ユーザー別・ラベル別・週別に集計 |
| projects.exports | store | タスク一覧の CSV をキューで作成し、完了をメールで知らせる |
| organizations.automation_rules | index, store, update, destroy | |
| organizations.webhooks | index, store, update, destroy | |
| dashboard | show | 自分の担当タスク、期限切れ、今週期限、最近の通知 |

## ドメインロジック

- **タスク番号**: プロジェクトの `next_task_number` をロックして採番し、`KEY-123` 形式で表示する。
- **並び順**: 移動先の列で position を詰め直す（移動元も詰め直す）。
- **WIP 制限**: 移動先の列の未完了タスク数が wip_limit に達していたら拒否する。
- **繰り返し**: daily/weekly/monthly の次回期限を計算する（月末は翌月の末日に丸める）。
- **自動化ルール**: トリガーごとに条件（優先度・ラベル・列・担当者の有無）を評価し、アクション（担当者設定・ラベル追加・優先度変更・列移動・コメント投稿）を順に実行する。ルールの実行が別のルールを起動するのは1段まで。
- **メンション**: コメント本文から `@name` を抽出し、組織のメンバーだけに絞る。
- **作業時間レポート**: 期間・ユーザー・ラベルで集計し、合計を時間と分で表す。
- **活動ログ**: タスクの作成・更新（変更した項目の前後の値）・移動・完了・コメント・添付を記録する。
- **Webhook**: 対象イベントで JSON を POST する。`X-Taskboard-Signature` に HMAC-SHA256 署名を付け、失敗したらキューで3回まで再試行し、配信結果を記録する。

## 非同期処理

| 種類 | 内容 |
|---|---|
| イベント | TaskCreated, TaskUpdated, TaskMoved, TaskAssigned, TaskCompleted, CommentPosted, AttachmentUploaded, MemberJoined |
| リスナー | 活動ログの記録、ウォッチャーとメンションへの通知、自動化ルールの実行、Webhook 配信ジョブの投入 |
| ジョブ | DeliverWebhook（再試行3回）、ExportTasks（CSV 作成）、SendDueReminders |
| スケジュール | 毎朝: 期限が翌日のタスクの担当者にリマインド。毎週月曜: 先週の作業時間ダイジェストを各メンバーにメール |
| メール | 招待、担当通知、メンション通知、期限リマインド、週次ダイジェスト、エクスポート完了 |

## テスト

- フィーチャーテスト: 各エンドポイントについて、未ログイン、権限なし（または他組織）、入力エラー、正常系を確認する。
- 単体テスト: 採番、並び替え、WIP 制限、繰り返しの次回期限、自動化ルールの評価、メンション抽出、作業時間の集計、Webhook 署名。
- Rust のフィーチャーテストは1つのテストバイナリにまとめる。

## 拡張

1万行以上にするため、マイルストーン、タスクの依存関係、個人アクセストークンと JSON API、CSV インポート、プランの上限、タスクテンプレート、組織内検索を足します。詳細は [CONTRACT.md](CONTRACT.md) の「拡張（第4段階）」にあります。
