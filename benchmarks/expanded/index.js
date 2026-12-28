import React, {useState} from 'react';
import {AppRegistry, Image, Pressable, StyleSheet, Text, View} from 'react-native';
import {advance} from './workload';
import icon from './icon';

function Counter(){
  const [state,show]=useState(()=>advance(-1));
  if(!global.HermesInternal||!global.nativeFabricUIManager||__DEV__)throw Error('릴리스 실행 조건 오류');
  return <View style={styles.page}>
    <Text style={styles.title}>{state.title}</Text>
    <Pressable accessibilityRole="button" accessibilityLabel="Next" style={styles.button}
      onPress={()=>show(advance(state.page))}>
      <Text style={styles.text} importantForAccessibility="no">Next</Text>
    </Pressable>
    <Image style={styles.icon} source={{uri:icon}} accessible={false} />
    {state.rows.map(value=><Text style={styles.line} key={value}>{value}</Text>)}
  </View>;
}

const styles=StyleSheet.create({
  page:{flex:1,backgroundColor:'#ffffff'},
  title:{width:320,height:48,lineHeight:48,fontSize:16,color:'#000000'},
  button:{width:120,height:48,alignItems:'center',justifyContent:'center',backgroundColor:'#dbeafe'},
  text:{fontSize:16,color:'#000000'},
  icon:{width:48,height:48},
  line:{width:320,height:40,lineHeight:40,fontSize:14,color:'#000000'},
});

AppRegistry.registerComponent('Counter',()=>Counter);
