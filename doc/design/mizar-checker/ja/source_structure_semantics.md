# Source Structure Semantics

> Canonical language: English. Japanese companion:
> [../en/source_structure_semantics.md](../en/source_structure_semantics.md).

この module は Step 5C.2 と [固定継承 view](./00.crate_plan.md#task-index) を所有する。`check_source` は元構文から抽出し、`check` は証明由来情報を与えない syntax-free candidate、
resolver-backed structure/member identity、および構造的に認証した source-local variable
identity を受け取り、structure definition、inheritance、constructor、selector、field
update、variable、equality claim を検査し、immutable output を公開する。
source-order の最初の semantic diagnostic で停止し、malformed または未認証 payload は
publication 前に拒否する。

入力 record の field は非公開で、constructor と getter のみを提供する。source に書かれた
member spelling と resolver の canonical spelling は分離して保持するため、structure-field
projection の primary spelling が結果型 token 由来でも、正確な resolver identity と origin を認証できる。

この exact slice の variable は `SymbolEnv` declaration ではない。producer は private な
`step5c2/variable` local/FQN namespace を使用し、checker は variable type を使用する前に
canonical module/spelling encoding、identity と spelling の一意性、正しい source
range/order、declared type、および declaration/reference の完全一致を要求する。

完全な実引数は既存 normalized type table に保持し、完全な辺から証明義務より先に identity/aggregate を固定する。
equals-selector 実装の source order と明示経路を保持する。Property は view 選択に影響せず、抽象 signature は値の等式を与えない。
具体対応・guard・storage 不動点は未解決の Core 義務である。不完全型の構築・forgetting、暗黙の値変更、extends-set は拒否する。
一般 Property admission、default、証明探索、overload 解決は対象外。
局所・量化束縛は構文上の scope を保持し、前提にする制約は atomic 等式だけとする。receiver と先行 constructor field を宣言順で依存 member guard に代入する。継承を含むパラメータ付き具体 Property 実装は instance-bound な一般 Property admission まで拒否する。private source intake もこの module が所有する。

[ローカル定義](source_sequent.md)では、`check_local_declaration` が検証済みモジュールからフィールド型が推移的に参照する先行宣言と、その後に対象の宣言を保持する。ローカル束縛は対象のブロックからのみ取得する。ローカルの識別子規則を使い、公開された各仮引数をスコープ内の束縛と順に照合する。後続の使用箇所や実装を証拠には使わない。

抽象 signature 対応は宣言済み child guard の下で任意の結果を検査し、抽象 selector を評価しない。ソースの全称等式制約は claim の前提として保持し、広い structure guard 上の一意性を導かない。

## Public Enum Policy

| Public enum | Compatibility policy |
|---|---|
| `SourceStructureType` | `#[non_exhaustive]`; later type forms を許容する。 |
| `SourceStructureMemberKind` | `#[non_exhaustive]`; later member roles を許容する。 |
| `SourceStructureInheritanceParent` | `#[non_exhaustive]`; later parent roots を許容する。 |
| `SourceStructureTerm` | `#[non_exhaustive]`; later term forms を許容する。 |
| `SourceStructureViewOperation` | `#[non_exhaustive]`; qua・外側 forgetting・storage・暗黙拡大を区別する。 |
| `SourceStructureDiagnosticPhase` | `#[non_exhaustive]`; later phases を許容する。 |
| `SourceStructurePayloadError` | `#[non_exhaustive]`; later payload failures を許容する。 |

この module が所有する exhaustive public enum exception はない。
