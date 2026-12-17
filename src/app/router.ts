import { createRouter, createWebHashHistory } from 'vue-router'
import Maintenance from '../features/maintenance/Maintenance.vue'
import Threads from '../features/threads/Threads.vue'
import Workbench from '../features/workbench/Workbench.vue'
import DesktopPets from '../features/desktop-pets/DesktopPets.vue'
import BehaviorPlugins from '../features/plugins/BehaviorPlugins.vue'
import Accounts from '../features/accounts/Accounts.vue'
import OfficialAccounts from '../features/accounts/OfficialAccounts.vue'
import Connections from '../features/connections/Connections.vue'
import Providers from '../features/providers/Providers.vue'
import Routing from '../features/routing/Routing.vue'
import RoutingGroups from '../features/routing-groups/RoutingGroups.vue'
import Gateway from '../features/gateway/Gateway.vue'
import EngineConsole from '../features/console/EngineConsole.vue'

/* 正式页面全部走真实管理能力。演示扩展、演示诊断与规划中人设已从导航移除，
   旧链接统一落到各自最接近的真实页面，未知路径回首页。 */
export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', component: Workbench, props: { tab: 'usage' }, meta: { night: true } },
    {
      path: '/workbench/requests',
      component: Workbench,
      props: { tab: 'requests' },
      meta: { night: true },
    },
    {
      path: '/workbench/sessions',
      component: Workbench,
      props: { tab: 'sessions' },
      meta: { night: true },
    },
    {
      path: '/workbench/context',
      component: Workbench,
      props: { tab: 'context' },
      meta: { night: true },
    },
    { path: '/threads', component: Threads, meta: { night: true } },
    { path: '/desktop-pets', component: DesktopPets, meta: { night: true } },
    { path: '/plugins', component: BehaviorPlugins, meta: { night: true } },
    { path: '/accounts', component: Accounts, meta: { night: true } },
    { path: '/accounts/official', component: OfficialAccounts, meta: { night: true } },
    { path: '/connections', component: Connections, meta: { night: true } },
    { path: '/providers', component: Providers, meta: { night: true } },
    { path: '/routing', component: Routing, meta: { night: true } },
    { path: '/routing-groups', component: RoutingGroups, meta: { night: true } },
    { path: '/gateway', component: Gateway, meta: { night: true } },
    { path: '/gateway/console', component: EngineConsole, meta: { night: true } },
    { path: '/maintenance', component: Maintenance, meta: { night: true } },
    { path: '/planned/history', redirect: '/threads' },
    { path: '/planned/accounts', redirect: '/accounts' },
    { path: '/planned/models', redirect: '/connections' },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
})
