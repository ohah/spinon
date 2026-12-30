// 같은 함수를 Chrome, Node의 문서 대역과 모바일 V8 세션에서 실행한다.
export function observeRangeText() {
  const results = [];
  const proto = HTMLInputElement.prototype;
  const descriptor = Object.getOwnPropertyDescriptor(proto, "setRangeText");
  const fn = descriptor?.value;
  const inspect = input => [input.value, input.selectionStart, input.selectionEnd, input.selectionDirection];

  function sample(label, args, selection = [1, 4, "backward"], configure) {
    const input = document.createElement("input");
    input.value = "a💙bcd";
    if (selection) input.setSelectionRange(...selection);
    const order = [];
    if (configure) args = configure(input, order);
    let status;
    try {
      const result = input.setRangeText(...args);
      status = result === undefined ? "ok" : "unexpected";
    } catch (error) { status = error.name; }
    results.push([label,status,...inspect(input),order.join("")]);
  }
  sample("initial-caret", ["한글"], null);
  sample("repeated-value",null,undefined,input=>{input.value=input.value;return ["A"];});
  sample("replaced-value",null,undefined,input=>{input.value="앞\n뒤";return ["!"];});
  sample("implicit", ["한글"]);
  sample("implicit-empty", [""], [2,2]);
  for (const mode of ["select","start","end","preserve"]) {
    sample(mode, ["안💜",1,3,mode]);
    sample(mode+"-delete", ["",1,5,mode]);
    sample(mode+"-insert", ["X",3,3,mode],[3,3]);
  }
  for (const [a,b] of [[0,0],[0,1],[1,1],[1,3],[2,2],[2,3],[3,3],[3,5],[4,5],[5,6],[6,6],[0,6]]) {
    sample("preserve-"+a+b, ["다",1,4],[a,b,"backward"]);
  }
  sample("append",["!",100,200,"select"]);
  sample("truncate",["B",3,-1,"end"]);
  sample("inside-pair",["X",2,3,"select"]);
  sample("unpaired",["\ud800",1,3,"end"]);
  sample("line-break",["\r\nA\n",1,3,"select"]);
  sample("same",["💙b",1,4],[1,4,"forward"]);
  sample("null",[null,1,3,undefined]);
  sample("undefined",[undefined]);
  sample("coerce",["x",1.7,4.9,"start",Symbol()]);
  sample("missing",[]);
  sample("two",["x",2]);
  sample("reverse",["x",6,3]);
  sample("reverse-outside",["x",21,20]);
  sample("unsigned",["x",-1,3]);
  sample("mode",["x",1,3,"SELECT"]);
  sample("mode-null",["x",1,3,null]);
  sample("symbol",[Symbol()]);
  sample("bigint",["x",1n,3]);
  sample("number",null,undefined,input=>{input.value="123";input.setAttribute("type","number");return ["x",2,1];});
  sample("convert",null,undefined,(input,order)=>[
    {toString(){order.push("a");return "ㄱ";}},
    {valueOf(){order.push("b");return 1;}},
    {valueOf(){order.push("c");return 3;}},
    {toString(){order.push("d");input.value="이름표";input.setSelectionRange(0,3);return "preserve";}}
  ]);
  sample("implicit-convert",null,undefined,input=>[{
    toString(){input.setSelectionRange(3,5);return "X";}
  }]);
  sample("throw",null,undefined,(input,order)=>[
    {toString(){order.push("a");return "x";}},
    {valueOf(){order.push("b");throw new RangeError();}},
    {valueOf(){order.push("c");return 3;}}
  ]);
  const empty = document.createElement("input");
  empty.setSelectionRange(0,0,"backward");
  empty.value = "";
  const emptyValue = inspect(empty);
  const field = document.createElement("input");
  field.value = "abc";
  field.setSelectionRange(1,2,"backward");
  field.value = "a\r\nbc";
  const sameLine = inspect(field);
  field.value = null;
  const cleared = inspect(field);
  let receiver;
  try { fn.call({},"x"); } catch (error) { receiver=error.name; }
  return {method:[fn?.length,descriptor?.writable,descriptor?.enumerable,descriptor?.configurable],receiver,results,emptyValue,sameLine,cleared};
}
