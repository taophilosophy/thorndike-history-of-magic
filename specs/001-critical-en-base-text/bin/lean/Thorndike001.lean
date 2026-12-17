import Init

/-!
# Thorndike001 — `specs/001-critical-en-base-text` 的 Lean 4 形式化模型

本文件把任务书的流程不变量与裁定规则写成 Lean 4 定理并机器证明。
边界：不证明原书内容或史实，不证明 OCR 准确率；模型为抽象模型。
依赖：仅 Lean 4 核心库 `Init`（无 Mathlib）。工具链版本见 `lean-toolchain`。
-/

namespace Thorndike001

/-- 印刷页标签（抽象）。 -/
abbrev PageId := Nat

/-- 一个有效扫描本/对校本。 -/
structure Copy where
  cid : String
  vol : Nat
  pages : List PageId
  isBaseline : Bool
  deriving DecidableEq, Repr

/-- 某副本对某印刷页的读数。 -/
structure Reading where
  cid : String
  page : PageId
  text : String
  deriving DecidableEq, Repr

/-- 裁定类型（与 `spec.md` §3.2 对齐）。 -/
inductive Verdict where
  | authorRevision
  | printingCorrection
  | originalMisprint
  | laterMisprint
  | scanArtifact
  | unresolved
  deriving DecidableEq, Repr

/-- 单条裁定记录。 -/
structure Adjudication where
  page : PageId
  chosen : String
  verdict : Verdict
  evidence : String
  deriving DecidableEq, Repr

/-- 流程动作；`translate` 默认被冻结。 -/
inductive Action where
  | transcribe
  | compare
  | adjudicate
  | assembleEn
  | translate
  deriving DecidableEq, Repr

/-- 一卷中筛出的底本条目。 -/
def baselinesOf (vol : Nat) (copies : List Copy) : List Copy :=
  copies.filter (fun c => c.vol == vol && c.isBaseline)

/-- 比较计划：所有有效副本的 `cid`。 -/
def plan (copies : List Copy) : List String :=
  copies.map (fun c => c.cid)

/-- 全量转写面：所有副本的全部页。 -/
def allPages (copies : List Copy) : List PageId :=
  copies.flatMap (fun c => c.pages)

/-- 一页的读数表是“完备异文表”：覆盖全部实际读数、无重复文本。 -/
structure DistinctTexts (rs : List Reading) where
  texts : List String
  covers : ∀ r ∈ rs, r.text ∈ texts
  sound : ∀ t ∈ texts, ∃ r ∈ rs, r.text = t
  nodup : texts.Nodup

/-- 取首个读数；空表则无裁定。 -/
def firstReading : List Reading → Option Reading
  | [] => none
  | r :: _ => some r

/-- 生成裁定：所采读法只能来自该页实际读数（不得臆造文字）。 -/
def adjudicateWith (verdict : Verdict) (evidence : String) (rs : List Reading) :
    Option Adjudication :=
  match firstReading rs with
  | none => none
  | some r =>
      some { page := r.page, chosen := r.text, verdict := verdict, evidence := evidence }

/-- 翻译放行：只有显式批准才允许 `translate`。 -/
def allowed (translationApproved : Bool) : Action → Bool
  | .translate => translationApproved
  | _ => true

/-! ## 必证定理 -/

/-- 存在唯一量词（核心库不提供 `∃!` 记法）。 -/
abbrev ExistsUnique {α : Type} (p : α → Prop) : Prop :=
  ∃ x : α, p x ∧ ∀ y : α, p y → y = x

/-- 任意恰有 1 项的列表存在唯一元素（一卷一底本的集合论骨架）。 -/
theorem existsUnique_of_length_one {α : Type} :
    ∀ (xs : List α), xs.length = 1 → ExistsUnique (fun x : α => x ∈ xs)
  | [], h => by simp at h
  | [a], _ => ⟨a, by simp, by intro y hy; simpa using hy⟩
  | _ :: _ :: _, h => by simp at h

/-- 若某卷筛出的底本列表长度恰为 1，则该卷存在唯一底本。 -/
theorem baseline_unique (vol : Nat) (copies : List Copy)
    (h : (baselinesOf vol copies).length = 1) :
    ExistsUnique (fun c : Copy => c ∈ baselinesOf vol copies) :=
  existsUnique_of_length_one _ h

/-- 比较计划覆盖副本全集中的每个副本（不得漏本）。 -/
theorem plan_covers (copies : List Copy) (c : Copy) (hc : c ∈ copies) :
    c.cid ∈ plan copies := by
  simp [plan]
  exact ⟨c, hc, rfl⟩

/-- 全量转写面覆盖每个副本的每一页（不得漏页）。 -/
theorem allPages_covers (copies : List Copy) (c : Copy) (hc : c ∈ copies)
    (p : PageId) (hp : p ∈ c.pages) : p ∈ allPages copies := by
  simp [allPages]
  exact ⟨c, hc, hp⟩

/-- 若两个副本对同一页有不同读数，则任意完备异文表至少列出 2 种读法。 -/
theorem distinct_len_two {rs : List Reading} (dt : DistinctTexts rs)
    {a b : Reading} (ha : a ∈ rs) (hb : b ∈ rs) (hab : a.text ≠ b.text) :
    2 ≤ dt.texts.length := by
  have ta : a.text ∈ dt.texts := dt.covers a ha
  have tb : b.text ∈ dt.texts := dt.covers b hb
  cases hts : dt.texts with
  | nil => simp [hts] at ta
  | cons x xs =>
      cases xs with
      | nil =>
          have hax : a.text = x := by simpa [hts] using ta
          have hbx : b.text = x := by simpa [hts] using tb
          exact absurd (hax.trans hbx.symm) hab
      | cons y ys =>
          simp

/-- 裁定所采用的读法必来自该页至少一个副本的实际读数（不得臆造文字）。 -/
theorem adjudicateWith_witnessed (v : Verdict) (e : String) (rs : List Reading)
    (a : Adjudication) (h : adjudicateWith v e rs = some a) :
    ∃ r ∈ rs, r.text = a.chosen ∧ a.verdict = v ∧ a.evidence = e ∧ a.page = r.page := by
  cases rs with
  | nil => simp [adjudicateWith, firstReading] at h
  | cons r0 rest =>
      simp [adjudicateWith, firstReading] at h
      subst h
      exact ⟨r0, by simp, rfl, rfl, rfl, rfl⟩

/-- 未获翻译批准时，`translate` 动作不可放行（中文翻译冻结）。 -/
theorem translate_requires_approval (a : Action) (h : allowed false a = true) :
    a ≠ Action.translate := by
  intro ha
  subst ha
  simp [allowed] at h

/-! ## 公理依赖检查（应不含 `sorryAx`） -/

#print axioms existsUnique_of_length_one
#print axioms baseline_unique
#print axioms plan_covers
#print axioms allPages_covers
#print axioms distinct_len_two
#print axioms adjudicateWith_witnessed
#print axioms translate_requires_approval

end Thorndike001
