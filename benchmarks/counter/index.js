import React, { useState } from 'react';
import { AppRegistry, Pressable, StyleSheet, Text, View } from 'react-native';

function Counter() {
  const [count, setCount] = useState(0);
  if (!global.HermesInternal || !global.nativeFabricUIManager || __DEV__) {
    throw new Error('Fabric과 Hermes를 사용하는 릴리스 빌드가 필요합니다.');
  }
  return <View style={styles.page}>
    <Text style={styles.line}>{'Count ' + count}</Text>
    <View style={styles.row}>
      <Pressable accessibilityRole="button" accessibilityLabel="Add" style={styles.button}
        onPress={() => setCount(n => Math.min(n + 1, 3))}>
        <Text style={styles.label} importantForAccessibility="no">Add</Text>
      </Pressable>
      <Pressable accessibilityRole="button" accessibilityLabel="Remove" style={styles.button}
        onPress={() => setCount(n => Math.max(n - 1, 0))}>
        <Text style={styles.label} importantForAccessibility="no">Remove</Text>
      </Pressable>
    </View>
    {[1, 2, 3].slice(0, count).map(n => <Text key={n} style={styles.line}>{'Item ' + n}</Text>)}
  </View>;
}

const styles = StyleSheet.create({
  page: { flex: 1, backgroundColor: '#ffffff' },
  line: { width: 120, height: 48, lineHeight: 48, fontSize: 16, color: '#000000' },
  row: { width: 240, flexDirection: 'row' },
  button: { width: 120, height: 48, alignItems: 'center', justifyContent: 'center', backgroundColor: '#dbeafe' },
  label: { fontSize: 16, color: '#000000' },
});

AppRegistry.registerComponent('Counter', () => Counter);
