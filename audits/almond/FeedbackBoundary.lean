import ECDSAAdd.Framework.Semantics

namespace AlmondAudit
open ECDSAAdd

/-- In the current challenge language, measurement records affect phase only. -/
theorem basis_independent (p : Program) (m n : List Bool) (s t : State)
    (h : s.basis = t.basis) : (run p m s).basis = (run p n t).basis := by
  induction p generalizing m n s t with
  | nil => exact h
  | cons i p ih =>
    cases i with
    | X w =>
      apply ih
      simp only [h]
    | CX c w =>
      apply ih
      simp only [h]
    | CCX a b w =>
      apply ih
      simp only [h]
    | measureX w c0 c1 =>
      apply ih
      simp [measureAndCorrect, h]

/-- A tiny retained-record feedback operation: copy the first measurement bit
into output wire 1. This is a language expressivity witness, NOT a point-adder. -/
def feedback (m : List Bool) (s : State) : State :=
  ⟨s.phase, writeBit s.basis 1 (m.headD false)⟩

theorem no_recordwise_translation :
    ¬ ∃ p : Program, ∀ m : List Bool, ∀ s : State,
      (run p m s).basis = (feedback m s).basis := by
  rintro ⟨p, hp⟩
  let s : State := ⟨false, fun _ => false⟩
  have h := basis_independent p [false] [true] s s rfl
  rw [hp, hp] at h
  have hh := congrFun h 1
  simp [feedback, writeBit] at hh

#print axioms basis_independent
#print axioms no_recordwise_translation
end AlmondAudit
