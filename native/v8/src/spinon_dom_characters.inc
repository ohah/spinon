R"SPINONJS(
  function dataRange(node, offset) {
    const data = read(query.textContent, nodeId(node)).text;
    if (offset > data.length) fail("IndexSizeError", "텍스트의 끝을 넘었습니다");
    return data;
  }

  function editData(node, offset, count, value) {
    // 문자열 변환으로 내용이 바뀔 수 있다. 추가 위치도 현재 길이에서 정한다.
    const data = dataRange(node, offset ?? 0);
    const start = offset ?? data.length;
    const end = Math.min(data.length, start + count);
    if (data.length - (end - start) + value.length > 1048576) {
      fail("QuotaExceededError", "텍스트 길이 한도를 넘었습니다");
    }
    setTextValue(node, data.slice(0, start) + value + data.slice(end));
  }

  class CharacterData extends Node {
    get length() {
      requireNodeType(this, 3, "CharacterData");
      return read(query.textContent, nodeId(this)).text.length;
    }

    get data() {
      requireNodeType(this, 3, "CharacterData");
      return read(query.textContent, nodeId(this)).text;
    }

    set data(value) {
      requireNodeType(this, 3, "CharacterData");
      setTextValue(this, value === null ? "" : toDOMString(value));
    }

    substringData(offset, count) {
      requireNodeType(this, 3, "CharacterData");
      requireArguments(arguments.length, 2, "substringData");
      const start = offset >>> 0, size = count >>> 0;
      return dataRange(this, start).slice(start, start + size);
    }

    appendData(value) {
      requireNodeType(this, 3, "CharacterData");
      requireArguments(arguments.length, 1, "appendData");
      editData(this, null, 0, toDOMString(value));
    }

    insertData(offset, value) {
      requireNodeType(this, 3, "CharacterData");
      requireArguments(arguments.length, 2, "insertData");
      editData(this, offset >>> 0, 0, toDOMString(value));
    }

    deleteData(offset, count) {
      requireNodeType(this, 3, "CharacterData");
      requireArguments(arguments.length, 2, "deleteData");
      editData(this, offset >>> 0, count >>> 0, "");
    }

    replaceData(offset, count, value) {
      requireNodeType(this, 3, "CharacterData");
      requireArguments(arguments.length, 3, "replaceData");
      editData(this, offset >>> 0, count >>> 0, toDOMString(value));
    }
  }
)SPINONJS"
