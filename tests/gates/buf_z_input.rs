//! §28.5 Table 28-4: a `buf` gate whose input is `z` drives `x`, like
//! `not`; 0, 1 and x pass through unchanged. The output was `z`, as if
//! the gate were a switch, for the plain, multi-output, strength,
//! delayed and gate-array forms.

use xezim::simulate;

fn line(src: &str) -> String {
    simulate(src, 100)
        .expect("simulate")
        .output
        .iter()
        .map(|l| l.message.clone())
        .find(|m| m.starts_with("T|"))
        .unwrap_or_default()
}

#[test]
fn buf_z_input_drives_x() {
    let out = line(
        r#"
module t;
  wire o, p, a, b, c;
  buf g1 (o, 1'bz);
  not g2 (p, 1'bz);
  buf g3 (a, 1'b0);
  buf g4 (b, 1'b1);
  buf g5 (c, 1'bx);
  initial begin
    #5 $display("T|o=%b p=%b a=%b b=%b c=%b", o, p, a, b, c);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(out, "T|o=x p=x a=0 b=1 c=x");
}

#[test]
fn buf_z_input_drives_x_in_every_form() {
    let out = line(
        r#"
module t;
  wire o1, o2, s, d, u;
  wire [1:0] arr;
  tri undriven;
  buf g1 (o1, o2, 1'bz);
  buf (strong1, weak0) g2 (s, 1'bz);
  buf #2 g3 (d, 1'bz);
  buf g4 (u, undriven);
  buf g5 [1:0] (arr, {1'bz, 1'b1});
  initial begin
    #5 $display("T|o1=%b o2=%b s=%b %v d=%b u=%b arr=%b", o1, o2, s, s, d, u, arr);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(out, "T|o1=x o2=x s=x 36X d=x u=x arr=x1");
}
