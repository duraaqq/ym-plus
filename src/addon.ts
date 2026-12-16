import {start} from './main'
// PulseSync WebHost v1 loads a definition factory from this public queue.
const env = window as Window & {__PULSESYNC_ADDON_QUEUE__?: Array<() => object>}
const queue = env.__PULSESYNC_ADDON_QUEUE__ ??= []
queue.push(() => ({
  id:'ym-plus-studio',
  name:'YM+ Студия',
  apiVersion:1,
  activate(){return start(true)}
}))
