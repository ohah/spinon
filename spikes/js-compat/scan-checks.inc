// 반복 입력의 원본은 소유자별 시계 세 개와 동일한 작업의 세션 보고다.
int CheckScanCosts() {
  auto session = Open();
  auto step = [&](const char *stage, const char *js) {
    Check(Eval(session, js) == 0, stage);
    std::printf("stage %s %s\n", stage, report);
  };
  spinon_fixture::measure_scans = true;
  step("create", R"(
    const batch = spinon.__internal.commitDocumentBatch;
    const gc = spinon.__internal.requestLifecycleCollectionForTesting;
    batch([{type:'createElement',id:1,name:'div'},{type:'append',parent:0,node:1}]);
    for(let i=0;i<16384;i+=128){
      const ops = [];
      for(let j=0;j<128;j++){
        const id=i+j+2;
        ops.push({type:'createText',id,data:'x'}, {type:'append',parent:1,node:id});
      }
      batch(ops);
    }
    let nodes = (() => {
      const root=document.documentElement;
      const result=[root,...root.childNodes];
      document.removeChild(root);
      if(result.length!==16385 || root.isConnected)throw Error('large detached tree');
      return result;
    })();
    const first = new WeakRef(nodes[1]);
    const last = new WeakRef(nodes[16384]);
  )");
  for (int i=0; i<12; ++i) {
    step("full", "if(nodes[0].firstChild !== nodes[1] || last.deref()!==nodes[16384])throw Error('full')");
  }
  step("reduce", "nodes = [nodes[1]]; gc()");
  for (int i=0; i<12; ++i) {
    step("single", "if(nodes[0]!==first.deref() || nodes[0].data!=='x' || last.deref())throw Error('single')");
  }
  step("release", "nodes = null; gc()");
  step("empty", "if(first.deref())throw Error('empty')");
  spinon_fixture::measure_scans = false;
  return 0;
}

int CheckScanRepeat() {
  auto session = Open();
  auto run = [&](const char *js) {
    Check(Eval(session, js) == 0, "회수 반복 평가");
    for (const char *key : {" document_collection_deferred=0 ", " document_collection_poisoned=0 ",
                            " document_collection_error=none "}) {
      Check(std::strstr(report, key), key);
    }
  };
  run(R"(
    const gc=spinon.__internal.requestLifecycleCollectionForTesting;
    let peer, weak, hits=0;
    function make(){
      const root=document.createElement('div');
      const button=document.createElement('button');
      button.addEventListener('count', e=>{if(e.target===button)hits++;});
      weak=new WeakRef(button);
      peer=document.createTextNode('abc');
      root.appendChild(button);
      root.appendChild(peer);
      document.appendChild(root);
      document.removeChild(root);
      gc();
    }
    function use(){
      const button=peer.parentNode.firstChild;
      if(button!==weak.deref())throw Error('identity');
      button.dispatchEvent(new Event('count'));
      peer=null;
      gc();
    }
  )");
  for (int i=1; i<=1024; ++i) {
    run("make()");
    Check(std::strstr(report, " document_nodes=3 "), "형제와 부모");
    run("use()");
    Check(std::strstr(report, " document_nodes=0 "), "분리 후 삭제");
    run("if(weak.deref())throw Error('leak')");
    for (const char *key : {" document_nodes=0 ", " document_string_units=0 ",
                            " document_collection_scanned_handles=0 "}) {
      Check(std::strstr(report, key), key);
    }
    if (i==1 || i%64==0) std::printf("repeat %d %s\n",i,report);
  }
  run("if(hits!==1024)throw Error('count')");
  std::puts("verified iterations=1024 hits=1024");
  return 0;
}
