[ ] Render Engine
  [ ] Mesh and Material Handles
  [ ] Move Vulkan resources out of MeshRendererComponent
  [ ] Share meshes and materials between Game Objects
  [ ] RenderScene
    [ ] Render Objects
    [ ] Camera Data
    [ ] Collect visible objects and transforms each frame
  [ ] Per-object model matrices
    [ ] Push Constants or Dynamic Uniform Buffers
  [ ] Separate camera, object and material data
  [ ] Record draw commands from the current RenderScene
  [ ] Split AppData
    [ ] Vulkan Context
    [ ] Swapchain Resources
    [ ] Frame Resources
    [ ] Resource Manager
  [ ] Fix resource lifetimes
    [X] Remove Clone from Vulkan resource owners
    [ ] Prevent double destruction
    [ ] Destroy buffers and images before freeing memory
    [ ] Clean up on initialization failure
    [ ] Wait for GPU work before destroying resources
  [ ] Swapchain recreation
    [ ] Update synchronization tracking
    [ ] Resize descriptor pools as needed
  [ ] Fix vertex attribute offsets (offset_of!)
[ ] Game Engine
  [ ] Move event loop and input handling out of the renderer
  [ ] Render two objects with the same mesh and different transforms
  [ ] Test moving, hiding, spawning and removing objects
[ ] Vulkan Validation
  [ ] Test resizing and shutdown
  [ ] Test cleanup on initialization failure
[ ] Transforms
  [ ] Position
  [ ] Rotation
  [ ] Scale
  [ ] Dynamically setting it
[ ] Dynamic Meshes
[ ] Shaders
  [ ] Auto-Compiler
[ ] Components
  [ ] Camera Component
  [ ] Player Movement Component
  [ ] Camera Movement Component
  [ ] Server/Client Component
  [ ] Sync Transform Component
[ ] PostFX
[ ] Culling
[ ] Sound (OpenAL)
[ ] Good input
[ ] Camera
[ ] Culling
[ ] GUI
[ ] Better support different kinds of model files
[ ] Lighting
[ ] Skybox
[ ] Physics
[ ] Children (Game Objects)
[ ] Raytracing
[ ] Networking API
  [ ] Sync Macro (for variables)
  [ ] isClient() function for the Components
  [ ] a way to force components to only run if it is the current client
