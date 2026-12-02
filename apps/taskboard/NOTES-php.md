# PHP 版の実装メモ（契約との差分）

## フェーズ1

- **リソースルートの HTTP メソッド:** `Route::resource` の update は `PUT` に加えて `PATCH` も受け付けます。`GET /` は `Route::redirect` なので全メソッドで `/dashboard` へ 302 します。契約の URL とメソッドはすべてそのまま動きます。
- **日時の JSON:** Eloquent 既定の `2026-12-02T03:55:08.000000Z`（UTC、マイクロ秒付きの ISO 8601）で出します。日付列（`due_on`, `spent_on`）は `date:Y-m-d` キャストで `YYYY-MM-DD` です。
- **モデルの JSON:** 「全列を出す」ので、契約の props に加えて外部キーや `created_at` などの列も含みます。password / remember_token / Webhook の secret / Invitation の token は `#[Hidden]` で出しません。
- **activities.project_id は null 可:** 組織単位の `member_joined` を記録できるようにするためです（SPEC では task_id だけが null 可）。Rust 版と合わせています。
- **User の通知:** SPEC の `notifications` 関係は `UserNotification` を返すので、Laravel の `Notifiable` トレイト（`notifications()` が衝突する）は外しています。メールは Mailable を直接送ります。
- **ログインの試行回数制限:** 契約にないので入れていません。
- **phpstan.neon:** `casts()` メソッドの列挙型キャストを Larastan に読ませるため、`parseModelCastsMethod: true` を加えました。

### 契約があいまいな点の解釈（Rust 版と合意済み）

- slug は ASCII の英小文字・数字以外が連続する部分を `-` 1つにします（`"Acme  Inc!"` → `acme-inc`）。
- `Organizations/Show` と `Projects/Index`（既定）はアーカイブ済みプロジェクトを含めません。`open_tasks_count` はサブタスクも数えます。
- アーカイブ済みプロジェクト: edit / update、参加者の追加・削除、列とラベルの書き込みは 403 です。アーカイブ・解除と、プロジェクトの削除（組織の admin 以上）はできます。GET の閲覧ページは表示します。
- `Projects/Show` の `can.update` は「タスクを書く」、`can.manage` は「プロジェクトを管理する」で、アーカイブ中でも true（解除ボタン用）です。`members` はプロジェクトを見られるユーザーです。
- `Projects/Create` と `Projects/Edit` の `members` は組織の全メンバーです（lead_id には guest 以外という検証があります）。
- 招待の承諾時のメール照合と、同じメールの未承諾招待の置き換えは、大文字小文字を区別しません。
- 列の更新で省略した項目は今の値のままです。作成時の `is_done` の既定は false です。
- 判定の順序: 組織のメンバーでない、または private プロジェクトを見られない → 404。次にアーカイブ済みへの書き込み → 403。最後に役割不足 → 403。

## フェーズ2

- **イベントはコミット後に配信:** タスク系のイベントと MemberJoined は `ShouldDispatchAfterCommit` を実装し、トランザクションがコミットされてから届きます。どのイベントにも、操作したユーザー（`actor`）を持たせています。
- **CommentEdited（SPEC にないイベント）:** コメントを編集したときに、新しくメンションされたユーザー ID を持たせて起こします。フェーズ3で通知に使います。CommentPosted は作成時だけです。
- **TaskUpdated の changes:** 変わった項目だけを `{項目: [前, 後]}` で持ちます。日付は `YYYY-MM-DD`、列挙値は小文字の文字列です。ラベルの付け替えは `{labels: [前のID配列, 後のID配列]}`（ID の昇順）で、集合が変わったときだけ起こします。
- **アップロードの mime:** ファイルの中身から判定し、判定できなければクライアントが送った値、それもなければ `application/octet-stream` にします。

### 契約があいまいな点の解釈（Rust 版と合意済み）

- **列とタスク:** 列にはサブタスクも含めた全タスクが入ります。並び順、末尾への配置、WIP の数はすべてそれを対象にします。WIP は未完了のタスクだけを数えます。
- **サブタスク:** 親と同じ列の末尾に作り、WIP の判定はしません。採番、reporter、ウォッチャー、TaskCreated は通常の作成と同じです。
- **done 列への作成:** completed_at を設定して作ります。TaskCompleted は起こさず、繰り返しの次回分も作りません。
- **移動:** /move で done 列に出入りしたときは TaskMoved も起こします。done 列どうしの移動では完了状態を変えません。
- **完了と再開:** 完了のエンドポイントでは、最初の done 列の末尾へ移します。再開では、最初の非 done 列の末尾へ移します。どちらも TaskMoved は起こさず、TaskCompleted か TaskReopened だけを起こします。移動先の列がなければその場に残します。
- **繰り返しの次回分:** reporter は完了したユーザーで、ウォッチャーもその人だけです。ラベルは引き継ぎ、parent_id は null です。置き場所は最初の非 done 列の末尾（なければ今の列）で、WIP は無視します。TaskCreated を起こし、引き継いだ担当者が完了したユーザーと違えば TaskAssigned も起こします。due_on がなければ、完了したユーザーのタイムゾーンでの今日を基準にします。
- **タスク一覧のフィルタ:**
  - サブタスクも含めます。
  - `due=week` は今日 ≤ due_on ≤ 今週の日曜、`overdue` は due_on < 今日です（どちらもユーザーのタイムゾーン）。
  - 不明な値や無効な値は無視します。
  - `filters` の prop は、送られた有効なキーだけを文字列で返します（何もなければ `{}`）。status の既定は open ですが、送られていなければ prop には入れません。
  - q の `%` と `_` は文字として扱い、大文字小文字を区別しません。
- **`members` の prop:** Tasks/Index、Create、Show、Edit の `members` は、プロジェクトを見られる guest 以外のユーザー（担当者にできる人）です。
- **担当の変更:** 変わらなければ何もしません。担当を外したときは TaskAssigned {from, to: null} を起こします。
- **タスクの削除:** サブタスクとその添付ファイル（ディスク上のファイルも）を消し、タスクが抜けたすべての列で position を振り直します。
- **ファイルの削除:** DELETE /tasks と DELETE /attachments は、DB のコミット後にディスクのファイルを消します。ファイルがなくてもエラーにしません。
- **メンション:** 契約の正規表現をそのまま使います。`@bob.` は `bob.` を取り出すので Bob に一致しません。`@bob!` は一致します。
- **チェックリスト:** 項目を削除したら、残りの position を振り直します。
- **Tasks/Show の並び:** コメントと添付は古い順、サブタスクは番号の昇順、ウォッチャーは名前順です。作業時間の一覧は spent_on の降順、次に id の降順です。
- **`can` 系の値:** `can_edit`、`can_delete`、`can.update` はエンドポイントと同じポリシーで決めるので、アーカイブ済みプロジェクトでは false になります。
