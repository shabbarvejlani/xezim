//! §13.4.3 with §13.5.3: a constant function call may omit an argument
//! that has a default value, and the default is inserted. The omitted
//! trailing actual bound 0 in constant evaluation, so a localparam set
//! from `cf()` elaborated as 0 while the same call at run time, an
//! empty placeholder and a named argument were all correct.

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
fn constant_function_omitted_argument_takes_its_default() {
    let out = line(
        r#"
package pk;
  function automatic int pf(input int n = 6); return n; endfunction
  localparam int PL = pf();
endpackage
module t;
  localparam int P = 7;
  function automatic int base(input int n = 3); return n; endfunction
  function automatic int cf(input int n = 4); return n; endfunction
  function automatic int cg(input int a, input int b = 10); return a + b; endfunction
  function automatic int ch(input int n = P + 1); return n; endfunction
  function automatic int ci(input int a = 1, input int b = a + 1, input int c = 10);
    return a * 100 + b * 10 + c;
  endfunction
  function automatic int cj(input int n = $clog2(16)); return n; endfunction
  function automatic int ck(input int n = base()); return n; endfunction
  function automatic string cs(input string s = "hi"); return s; endfunction
  function automatic real cr(input real r = 1.5); return r; endfunction
  function int cst(input int n = 5); return n; endfunction
  localparam int L = cf();
  localparam int M = cg(1);
  localparam int N = ch();
  localparam int A = ci();
  localparam int B = ci(, , 7);
  localparam int C = ci(.c(1), .a(4));
  localparam int D = cj();
  localparam int E = ck();
  localparam string F = cs();
  localparam real G = cr();
  localparam int H = pk::PL;
  localparam int I = pk::pf();
  localparam int S = cst();
  localparam int X = cf(9);
  logic [cf() - 1:0] v;
  initial begin
    $display("T|L=%0d M=%0d N=%0d A=%0d B=%0d C=%0d D=%0d E=%0d F=%s G=%f H=%0d I=%0d S=%0d X=%0d bits=%0d rt=%0d",
      L, M, N, A, B, C, D, E, F, G, H, I, S, X, $bits(v), cf());
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        out,
        "T|L=4 M=11 N=8 A=130 B=127 C=451 D=4 E=3 F=hi G=1.500000 H=6 I=6 S=5 X=9 bits=4 rt=4"
    );
}
