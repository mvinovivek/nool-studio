<script>
  import { fly } from 'svelte/transition'
  import { enter } from './motion.js'
  import Home from './Home.svelte'
  import Credits from './Credits.svelte'
  import NewProject from './NewProject.svelte'
  import ProjectView from './ProjectView.svelte'
  import Viewer from './Viewer.svelte'
  import Doubts from './Doubts.svelte'

  let screen = $state('home') // home | new | project | page | doubts | credits
  let opened = $state(null) // { path, project, note }
  let part = $state(0)

  function show(result) {
    opened = result
    screen = 'project'
  }
</script>

{#key screen}
  <div in:fly={enter}>
    {#if screen === 'new'}
      <NewProject oncreated={show} oncancel={() => (screen = 'home')} />
    {:else if screen === 'project'}
      <ProjectView
        {opened}
        onchange={(project) => (opened.project = project)}
        onread={(n) => {
          part = n
          screen = 'page'
        }}
        onclose={() => (screen = 'home')}
        ondoubts={() => (screen = 'doubts')}
      />
    {:else if screen === 'page'}
      <Viewer project={opened.project} {part} onchange={(project) => (opened.project = project)} onback={() => (screen = 'project')} />
    {:else if screen === 'credits'}
      <Credits onback={() => (screen = 'home')} />
    {:else if screen === 'doubts'}
      <Doubts onback={() => (screen = 'project')} />
    {:else}
      <Home onnew={() => (screen = 'new')} onopened={show} oncredits={() => (screen = 'credits')} />
    {/if}
  </div>
{/key}
