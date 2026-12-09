
#[cfg(test)] mod audit_tests {
    use super::*;
    #[test]
    fn synthetic_linear_fingerprint_collision() {
        let mut t = T::new(false);
        for q in 0..65u16 { t.step(&[2, 0, q, N16]); }
        let mut basis = [(0u64, 0u128); 64];
        let mut dependency = 0u128;
        for q in 0..65usize {
            let mut value = t.val(q);
            let mut mask = 1u128 << q;
            while value != 0 {
                let i = 63 - value.leading_zeros() as usize;
                if basis[i].0 == 0 { basis[i] = (value, mask); break; }
                value ^= basis[i].0;
                mask ^= basis[i].1;
            }
            if value == 0 { dependency = mask; break; }
        }
        assert_ne!(dependency, 0);
        let witness = dependency.trailing_zeros() as usize;
        let mut concrete = [false; 1024];
        concrete[witness] = true;
        let mut selected = Vec::new();
        for q in 0..65usize {
            if dependency >> q & 1 == 1 {
                selected.push(q);
                t.step(&[8, q as u16, 100, N16]);
                concrete[100] ^= concrete[q];
            }
        }
        assert!(t.rfree(100), "fingerprint tracker declares target zero");
        assert!(concrete[100], "concrete target is one");
        println!("synthetic collision: selected={:?}; input wire {}=1, other inputs=0; tracker_zero=true, actual_bit=true", selected, witness);
    }
    #[test]
    fn premature_premise_drops_guard() {
        let mut t = T::new(true);
        t.step(&[15, 768, N16, N16]);
        t.step(&[6, 100, N16, N16]);
        t.step(&[16, N16, N16, N16]);
        t.step(&[6, 100, N16, N16]);
        assert!(t.rfree(100));
        // With guard 768=false, only the second X executes, so the bit is 1.
        println!("synthetic premise witness: guard768=false => actual_bit=true, tracker_zero=true");
    }
}
