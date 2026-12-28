(async()=>{
  const source=new ReadableStream({start(c){c.enqueue(Uint8Array.of(1,2));c.close()}});
  const a=new Response(source), b=a.clone();
  (await a.body.getReader().read()).value[0]=8;
  const out={clone:(await b.bytes())[0]};
  for(const name of ['bytes','text','blob','read','json','arrayBuffer']){
    const reason={cause:true},response=new Response(new ReadableStream({pull(){throw reason}}));
    try{await (name==='read'?response.body.getReader().read():response[name]())}
    catch(e){out[name]=e===reason?'same':e.name}
  }
  return out;
})()
