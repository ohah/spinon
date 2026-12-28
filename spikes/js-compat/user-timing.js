(() => {
  const p=performance, rows=[];
  const add=(...row)=>rows.push(row);
  const own=()=>p.getEntries().filter(e=>e.entryType==='mark'||e.entryType==='measure');
  const fields=e=>[e.entryType,e.name,e.startTime,e.duration,e.detail];
  const error=f=>{try{f();return null;}catch(e){return [e.name,e.code??0,e instanceof DOMException];}};
  p.clearMarks();
  p.clearMeasures();
  const first=p.mark('a',{startTime:8,detail:'안녕'});
  const last=p.mark('a',{startTime:2,detail:false});
  const finish=p.mark('b',{startTime:12});
  add('mark',fields(first),fields(last),fields(finish));
  add('methods',...['mark','measure','clearMarks','clearMeasures','getEntries','getEntriesByName','getEntriesByType'].map(k=>p[k].length));
  add('copy',first===p.getEntriesByType('mark').at(-2),first instanceof PerformanceMark,
      first instanceof PerformanceEntry,Object.prototype.toString.call(first),
      ['entryType','name','startTime','duration'].map(key=>first.toJSON()[key]));
  const m=p.measure('a','a','b');
  add('range',fields(m),m instanceof PerformanceMeasure,m instanceof PerformanceEntry,Object.prototype.toString.call(m));
  add('options',fields(p.measure('c',{start:3,end:7,detail:7})),
      fields(p.measure('d',{start:'a',duration:3})),fields(p.measure('e',{end:'b',duration:5})),
      fields(p.measure('f',{start:10,end:4})),fields(p.measure('g',{end:2,duration:6})));
  p.mark('같음',{startTime:2});
  add('order',own().map(e=>[e.name,e.entryType,e.startTime]));
  const selection=p.getEntriesByName('a');
  selection.pop();
  add('query',p.getEntriesByName('a').map(fields),p.getEntriesByName('a','mark').length,
      p.getEntriesByName('a','measure').length,p.getEntriesByType('no-entry').length);
  add('negativeDuration',fields(p.measure('x',{start:1,duration:-1})));
  const detached=new PerformanceMark('detached',{startTime:1});
  add('detached',fields(detached),p.getEntriesByName('detached').length);
  const pair={color:'primary',properties:[['이름',1]],tooltipText:''};
  const detail={devtools:pair,again:pair};
  detail.self=detail;
  const saved=p.mark('snapshot',{startTime:1,detail});
  const savedRange=p.measure('snapshot',{start:1,end:2,detail});
  pair.color='changed';
  pair.properties[0][1]=2;
  for (const entry of [saved,savedRange]) {
    const item=entry.detail;
    add('detail',entry.entryType,item!==detail,item===entry.detail,item.self===item,
        item.devtools===item.again,item.devtools.color,item.devtools.properties);
  }
  add('separate',saved.detail!==savedRange.detail);
  const before=own().length;
  for (const [key,f] of Object.entries({
    callback:()=>p.mark('fn',{detail:{f(){}}}),
    getter:()=>p.measure('getter',{start:0,detail:{get a(){throw new RangeError();}}}),
    missing:()=>p.measure('x','lost'), empty:()=>p.mark(),invalid:()=>p.mark('x',{startTime:-1}),
    infinite:()=>p.mark('x',{startTime:Infinity}),bad:()=>p.measure('x',{start:NaN}),
    negative:()=>p.measure('x',{start:-1}),duration:()=>p.measure('x',{duration:1}),
    all:()=>p.measure('x',{start:1,duration:2,end:3}),mixed:()=>p.measure('x',{start:1},'a'),
    receiver:()=>p.mark.call({},'a'),
    construct:()=>new p.mark('x'),read:()=>p.getEntriesByName(),type:()=>p.getEntriesByType(),
    invalidName:()=>p.mark(Symbol()), forbidden:()=>new PerformanceMeasure()
  })) add(key,error(f));
  add('atomic',own().length===before);
  p.clearMarks('a');
  add('partial',p.getEntriesByName('a').map(fields),error(()=>p.measure('x','a')));
  p.clearMeasures('a');
  add('deleted',p.getEntriesByName('a').length);
  p.clearMarks();
  p.clearMeasures();
  const start=p.now();
  const point=p.mark('timer');
  const elapsed=p.measure('clock','timer');
  const end=p.now();
  add('clock',start<=point.startTime,elapsed.startTime===point.startTime,
      elapsed.duration>=0,elapsed.startTime+elapsed.duration<=end+1e-8);
  p.clearMarks();
  p.clearMeasures();
  add('empty',own().length);
  return rows;
})()
