const { getDefaultConfig, mergeConfig } = require('@react-native/metro-config');

module.exports = mergeConfig(getDefaultConfig(__dirname), {
  maxWorkers: 4,
  resolver: { useWatchman: false },
});
