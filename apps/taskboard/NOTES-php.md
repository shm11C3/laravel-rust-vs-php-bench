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

## フェーズ3

- **リスナーの実行方式:** 活動ログ（`RecordActivity`）、自動化（`RunAutomationRules`）、Webhook の投入（`QueueWebhookDeliveries`）は、コミット後に同じプロセスで同期実行します。通知とメール（`SendNotifications`）はキューに入るリスナーです。メールはすべて通常の Mailable で、キューに入るリスナーやジョブの中から送ります。
- **自動化の連鎖の数え方:** ルールの実行中に起きたイベントを見分けるため、自動化サービスはシングルトンで入れ子の深さを数えます（そのため自動化のリスナーは同期実行です）。
- **TaskBoard::update:** 渡さなかった項目は今の値のままにしました（自動化の set_priority で使うため）。編集フォームで priority / recurrence が null や省略なら none にする処理は `UpdateTaskRequest` に移しました。HTTP の挙動は変わりません。
- **jsonb のキー順:** PostgreSQL の jsonb はオブジェクトのキーを並べ替えます（例: `{field, value, operator}`）。値は同じです。
- **既定の `inspire` コマンド:** `routes/console.php` から外し、スケジュールだけにしました。

### 契約があいまいな点の解釈

- **活動ログ:**
  - properties は契約どおりです。task_moved の from_column / to_column は列 ID です。項目のない種類（task_created など）は空のオブジェクトにします。JSON の `properties` は常にオブジェクト（`{}`）で出します。Tasks/Show の activities も同じ形にそろえ、並びは created_at の降順、次に id の降順です。
  - member_joined は組織単位で、project_id と task_id は null、user_id は参加した人です。そのためプロジェクトの活動一覧には出ません。
  - TaskReopened は活動ログだけに記録します（Webhook のイベント名がないため）。CommentEdited は活動ログにも Webhook にも出しません。
- **通知:**
  - task_assigned は、担当者が null でなく、操作した人と違うときだけ送ります。自動化の set_assignee でも同じです。
  - mentioned は、CommentPosted のメンションと CommentEdited の新しいメンションに送ります。通知とメールの actor_name はコメントの作成者です（admin が編集した場合も）。
  - commented は、作成者とメンションされた人を除くウォッチャー全員に送ります。メールは送りません。プロジェクトを見られなくなったウォッチャーも除きません。
  - data は `{task_key, task_title, actor_name}` です。excerpt は mentioned と commented だけに付け、本文の先頭100文字（コードポイント）で、長ければ末尾に `...` を付けます。due_soon の actor_name は null です。
- **通知の一覧と既読:**
  - 一覧の並びは、未読が先、次に created_at の降順、次に id の降順です。ダッシュボードは既読・未読を問わず created_at の降順、次に id の降順で5件です。
  - 既読済みの1件をもう一度既読にしても read_at は変えません。存在しない notification_id は 404、整数でなければ `notification_id` エラーです。
- **活動一覧:** created_at の降順、次に id の降順です。
- **保存フィルタ:**
  - filters は必須ですが、空のオブジェクト `{}` は許します（未完了タスクの既定の一覧を表します）。
  - キーは6つに限ります。知らないキーは `filters` エラーです。値は文字列で200字以内とし、違反は `filters.{キー}` エラーです。null の値は保存しません。
  - 作成は「プロジェクトを見る」で、アーカイブ済みでもできます（個人の設定のため）。一覧は name の昇順です。
- **作業時間レポート:**
  - from / to は `YYYY-MM-DD` だけを受け付けます。片方だけ送られたときは、to の既定が今日、from の既定が to の27日前です。
  - 期間の日数は両端を含めて数え、366日までは許します（367日から `to` エラー）。
  - 集計の対象は、プロジェクトのタスク（サブタスクを含む）の作業時間のうち、spent_on が期間内のものです。ラベルは今付いているものを使います。今はメンバーでないユーザーも by_user に出します。
  - 同じ分数の並びは id の昇順です。ラベルなしの行は、同じ分数のラベルの後ろに置きます。ラベルなしの作業時間がなければ、その行は出しません。
  - by_week は、期間と重なる週の月曜日をすべて出します（最初の week_start は from より前のことがあります）。数えるのは期間内の作業時間だけです。
- **エクスポート:**
  - status は null か省略なら all、不正なら `status` エラーです。
  - CSV はサブタスクを含めて number の昇順に並べます。ファイル名の時刻はジョブ実行時の UTC です。
  - 引用符で囲むのは `,` `"` CR LF を含むフィールドだけで、`"` は2つ重ねます。行末は `\n` です。
  - 各列の値:
    - assignee は名前、due_on は `YYYY-MM-DD`、空なら空文字にします。
    - completed_at は UTC の `YYYY-MM-DDTHH:MM:SSZ` です。
    - labels はラベル名を名前順に `;` でつなぎます。
  - ダウンロード用のエンドポイントがないので、ExportReadyMail に CSV を添付します。
- **自動化ルールの画面と入力:**
  - 画面の props:
    - rules は id 順です。
    - projects は組織の全プロジェクト（private とアーカイブ済みを含む）を名前順に並べます。columns は位置順の {id, name}、labels は名前順です。
    - members は guest を含む組織の全メンバーを名前順に並べます。
  - enabled は任意です。作成では省略すると true、更新では省略すると今の値のままです。conditions は必須の配列で、空でもかまいません。actions は1件以上です。
  - value の検証は is / is_not の条件にだけ行います。is_set / is_not_set の value は無視し、null で保存します。条件の assignee の null は「担当者なし」を表します。
  - project_id が無効なときは、ラベルと列の所属は検証しません（`project_id` エラーだけを出します）。
  - post_comment は前後の空白を除いてから1〜1000字で検証します。保存する値は、ID を整数、priority とコメントを文字列にそろえます。
- **自動化の実行:**
  - is_set は、priority なら none 以外、label なら何か付いている、column なら常に真、assignee なら担当者ありです。
  - 各ルールは id 順に、それより前のルールのアクションを反映した今のタスクで評価します。
  - アクションの扱い:
    - set_assignee の null は担当を外します。担当者にできる人（プロジェクトを見られる guest 以外のメンバー）でなければ飛ばします。
    - add_label は、ラベルがプロジェクトに残っていなければ飛ばし、付いていれば何もしません。
    - move_to_column は、列がなければ飛ばし、今の列と同じなら何もしません。WIP は無視し、末尾に置きます。done 列なら完了扱いです。
    - post_comment は、きっかけのユーザーがコメントのエンドポイントで投稿したのと同じに扱います（メンション、ウォッチャー登録、CommentPosted）。
  - 連鎖: アクションが起こしたイベントは、種類を問わず（ルールが完了させた繰り返しタスクの task_created も含めて）1段だけルールを起動します。
  - due_soon のアクションは担当者を操作した人として実行します。
- **Webhook:**
  - occurred_at は `2026-12-02T10:00:00.000000Z` の形（UTC、ISO 8601）です。
  - data はページの props と同じ規則で書き出したレコードです。
    - タスクは全列と key です。
    - コメントと添付は全列です（添付は path を含みます）。
    - member.joined はメンバーシップの全列と user {id, name, email} です。
  - 本文はスラッシュと Unicode をエスケープしない JSON で、送った本文そのものに署名します。
  - DeliverWebhook は再試行の待ちを10秒、60秒にしました。接続できない場合やタイムアウトでも WebhookDelivery を記録し、status_code は null です。実行時に無効になっていた Webhook には送らず、記録もしません。削除された Webhook のジョブは捨てます。
  - 入力: events の重複と不明な値は `events.N` エラーです。enabled は任意で、作成時の既定は true です。secret はどの画面にも出しません。
  - 一覧: Webhook は id 順です。recent_deliveries は attempted_at の降順、次に id の降順で5件で、配信行の全列を出します。
- **ダッシュボード:**
  - 対象は今見られるプロジェクトのタスクだけです（アーカイブ済みは含めます）。
  - 並びはどれも due_on の昇順（null は最後）、次に id の昇順です。overdue と due_this_week は件数を制限しません。
  - organizations は名前順です（大文字小文字を区別しない自然順）。
- **期限リマインド:**
  - 「明日」は担当者のタイムゾーンで決めます。アーカイブ済みプロジェクトのタスクは対象外で、そのルールも動きません。
  - 同じ日に2回実行すると2回送ります。
- **週次ダイジェスト:**
  - 実行時刻から UTC で先週の月〜日を決めます。
  - プロジェクト別の合計は、分の降順、次にプロジェクト名の昇順で、key と name を付けます。今アクセスできるかどうかは問いません。

## フェーズ4

- **マイグレーション:** 既存のものは変えず、`2026_12_02_000022`〜`000026` を足しました（milestones、tasks.milestone_id、task_dependencies、api_tokens、task_templates）。tasks.milestone_id は `nullOnDelete` の外部キー、依存関係は両側とも `cascadeOnDelete` です。milestones と task_templates は (project_id, name) で一意です。
- **Sanctum は使っていません:** Sanctum のトークンは `id|平文` の形で、`personal_access_tokens`（ポリモーフィック）に保存するため、契約の `tb_` + 40字と `api_tokens.token_hash` に合いません。代わりに `Auth::viaRequest('api-token', …)` で `api` ガードを作り、`auth:api` で認証します。User には Sanctum に似た `HasApiTokens` トレイト（`currentApiToken()`）を付けました。
- **API のミドルウェアの順:** `auth:api`（401）→ `throttle:api`（429）→ `ability:read|write`（403）→ ルートモデル結合（404）→ ポリシー（403/404）→ 入力（422）の順に判定します。能力の判定はレコードの検索より前なので、read だけのトークンで存在しないタスクを DELETE すると 403 です。401 は数えず、403 以降は1分60回に数えます。
- **API はセッションを使いません:** `routes/api.php`（`/api` 接頭辞、`api` グループ）に置いたので、Web のログインでは API に入れません（401）。
- **テストのガード:** `viaRequest` のガードはユーザーをキャッシュするので、テストではトークンを替えるたびに `forgetGuards()` します（`TestCase::withBearer`）。

### 契約があいまいな点の解釈

- **マイルストーン:**
  - 一覧の並びは、未完了が先、次に due_on の昇順（null は最後）、次に id の昇順です。Tasks/Create・Edit・Show の `milestones` も同じ並びで、未完了のものだけ {id, name} を出します。
  - マイルストーンの JSON は全列（starts_on と due_on は `YYYY-MM-DD`）と `progress` です。
  - percent は四捨五入（0.5 は切り上げ）です。進捗の数には、milestone_id を持つすべてのタスク（サブタスクも）を数えます。
  - Milestones/Show の `tasks` は number の昇順です。`project` は {id, key, name, organization_id, archived_at, visibility} です。
  - due_on ≥ starts_on の検証は、両方が有効な日付のときだけ行います（違反は `due_on` エラー）。
  - 閉じたマイルストーンをもう一度閉じても closed_at は変えません。再開は常に null にします。
  - タスクの作成・更新では、閉じたマイルストーンも受け付けます（同じプロジェクトであればよい）。Web の更新で milestone_id を送らなければ今の値のままです（null を送れば外します）。変わったときは TaskUpdated の changes に `milestone_id: [前, 後]` が入ります。
  - マイルストーンを削除しても、タスクの TaskUpdated は起こしません（外部キーで null にするだけです）。
  - バーンダウン: 作成日と完了日は閲覧者の timezone で日付にしてから数えます。期間の始まりが starts_on もタスクもないときは今日です。日数の上限は設けていません。
- **依存関係:**
  - 検証の順は、必須 → 整数 → 同じプロジェクトのタスク → 自分自身でない → 重複でない → 循環しない、で、最初の1つだけを `blocked_by_id` に出します。循環の判定は、プロジェクトの依存関係をすべて読み、追加する blocked_by から「ブロッカーをたどって」task に戻れるかで決めます。
  - 同じプロジェクトのタスクなら、サブタスクを含めてどれでもブロッカーにできます。完了済みのタスクもブロッカーにできます（未完了のものだけが完了を妨げます）。
  - 削除は、どちら側から消しても依存の task_id（ブロックされている側）の /tasks/{id} へ戻ります。
  - blocked_by と blocking は依存の id の昇順です。
  - 「完了を妨げる」のは、まだ完了していないタスクを完了させる操作だけです。完了エンドポイントでは、完了済みなら（ブロッカーがあっても）何もしません。/move では done 列へ入って完了になる場合だけ `column_id` エラーで、WIP の判定より先に見ます。done 列どうしの移動や、完了済みタスクの移動は妨げません。
  - 繰り返しタスクの次回分には依存関係を引き継ぎません。依存関係の追加・削除では活動ログもイベントも起こしません。
- **トークン:**
  - abilities の重複と不明な値は `abilities.N` エラーで、保存は送られた順です。read と write は独立していて、write だけのトークンは GET できません（403）。
  - expires_at は作成時刻 + expires_in_days 日（時刻まで）です。`expires_at < 今` で期限切れです。
  - Tokens/Index は新しい順（id の降順）で、期限切れのトークンも出します。token_hash はどの画面にも出しません。
  - 平文はセッションの flash（共有 props の `flash.token`）で1回だけ渡します。
  - last_used_at は 2xx の応答のときだけ更新します（404 などでは更新しません）。
- **API の応答:**
  - 401 は `{"message": "Unauthenticated."}`、403・404・429 も `{message}` です。
  - GET /api/v1/projects は id の昇順で、プロジェクトの全列です。GET /api/v1/projects/{p} の columns は位置順の {id, name, position, wip_limit, is_done}、labels は名前順の LabelRef です。
  - 一覧（projects、tasks）は Web と同じ平らなページネーション（`data`, `current_page`, `last_page`, `per_page`, `total`, `links` …）です。
  - PATCH /api/v1/tasks/{t} は 200 で `{data: Tasks/Show の task と同じ形}` を返します。項目は Web の更新と同じ（milestone_id を含む）で、送った項目だけ検証して更新します。priority と recurrence の null は none にします。
  - GET /api/v1/tasks/{t}/time-entries は `{data: [{id, spent_on, minutes, note, user, created_at}], total_minutes}`（spent_on の降順、次に id の降順）で、POST は 201 で `{data: 同じ形}` です。
  - コメントの投稿は Web と同じ「コメント」の権限です（guest も、トークンに write があれば投稿できます）。
- **CSV インポート:**
  - アップロードしたファイルは local ディスクの `imports/` に置き、ジョブの最後に消します。ジョブの実行時には権限を確かめ直しません。
  - CSV は RFC 4180 として読みます（引用符の中のカンマ・改行、`""` のエスケープ、CRLF/LF）。先頭の UTF-8 BOM は除きます。
  - 見出しは前後の空白を除き、大文字小文字を区別しません。同じ列名が2つあれば最初のものを使います。title の列がなければ、何も作らずに行1のエラー「The title column is missing.」だけを出します。空のファイルは行1の「The file is empty.」です。
  - 行番号は CSV のレコード番号で、見出しが1です（引用符の中の改行で物理行とずれることがあります）。すべての値が空のレコードは飛ばしますが、番号は数えます。
  - 値はすべて前後の空白を除きます。空の値は null（priority は none）です。
  - 各行の検証は列ごとに行い、エラーは1件ずつ `{line, message}` で、title, description, priority, assignee_email, due_on, estimate_minutes, labels の順に出します。
    - title: 必須・200字以内
    - description: 20000字以内
    - priority: 大文字小文字を区別しない列挙値
    - assignee_email: 大文字小文字を区別せず、担当者にできる人（プロジェクトを見られる guest 以外のメンバー）のメール
    - due_on: `YYYY-MM-DD` の実在する日付
    - estimate_minutes: 1〜100000 の数字だけの整数
    - labels: `;` で分け、空と重複を除き、各30字以内（ラベル名の上限に合わせました）
  - ラベル名はそのプロジェクトのラベルと完全一致（大文字小文字を区別）で探し、なければ `#64748B` で作ります。
  - タスクの作成は Web の作成と同じで、最初の列の WIP も守ります。WIP を超えた行は「This column has reached its WIP limit.」のエラーになり、その行のために作ったラベルも取り消します（行ごとのトランザクション）。
  - ImportFinishedMail のエラーは行番号の昇順です。
- **プランの上限:**
  - メンバー数 = メンバーシップ + 未承諾かつ期限内の招待です。
  - 招待の作成では、同じメール（大文字小文字を区別しない）の未承諾の招待は置き換えるので数えません。招待の承諾では、その招待自身を数えません（承諾しても数は増えないため）。どちらも「残りの数 ≥ 上限」で `plan` / `token` エラーです。
  - アーカイブの解除は、そのプロジェクトがアーカイブ済みのときだけ判定します（済みでなければ何もせず成功）。
  - プロジェクトの作成の `plan` エラーは、ほかの入力エラーと一緒に出ます。プランを下げる更新は、上限を超えていても拒みません。
  - usage の members は上と同じ数え方です。
- **テンプレート:**
  - 一覧は name の昇順、次に id の昇順で、全列（label_ids と checklist は配列）を出します。
  - description は20000字以内（タスクと同じ）にしました。priority は null 可で、null か省略なら none です。label_ids と checklist は省略・null なら空配列で保存します。label_ids は重複を除いて整数で保存します。
  - checklist の各要素は必須の文字列（空文字は `checklist.N` エラー）です。51件以上は `checklist` エラーです。
  - タスクの作成は Web の作成と同じ処理で、最初の列に置き、WIP を守ります（超えたら `column_id` エラーで直前のページへ戻ります）。チェックリストは position 0 から順に未完了で作ります。
- **検索:**
  - q は前後の空白を除いてから長さ（コードポイント）を見ます。`q` の prop は、送られていなければ null、送られていれば空白を除いた文字列です。
  - キーの完全一致は `^[A-Za-z]{2,6}-\d+$`（大文字小文字を区別しない）です。
  - 「新しい順」は created_at の降順、次に id の降順です。
  - excerpt は、本文の中で大文字小文字を区別せずに最初に見つかった位置の前40字・一致部分・後40字で、省略記号は付けません。見つからなければ先頭から 80 + q の長さの字数です。
  - LIKE の `%` `_` は文字として扱います（タスク一覧の q と同じ）。
