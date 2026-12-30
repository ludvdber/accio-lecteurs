//! Les banques BNKl, le codage EA-XA et la table des sons.
#![no_main]

use lecteurs::banque_ea;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    for numero in 0..4 {
        let _ = banque_ea::echantillon(donnees, numero);
    }
    assert!(banque_ea::decoder_ea_xa(donnees, 0, 1000).len() <= 1000);
    let _ = banque_ea::table_sons(donnees, "b");
});
