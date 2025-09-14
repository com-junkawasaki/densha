// Densha Tauri Example Application Frontend
// This script demonstrates IPC communication and state management

const { invoke } = window.__TAURI__.tauri;

class DenshaTauriExample {
    constructor() {
        this.currentPage = '/';
        this.init();
    }

    async init() {
        this.bindEvents();
        await this.loadPage('/');
    }

    bindEvents() {
        // Navigation buttons
        document.getElementById('home-btn').addEventListener('click', () => this.navigate('/'));
        document.getElementById('about-btn').addEventListener('click', () => this.navigate('/about'));
        document.getElementById('api-demo-btn').addEventListener('click', () => this.navigate('/api-demo'));

        // Handle browser back/forward buttons
        window.addEventListener('popstate', (event) => {
            if (event.state && event.state.page) {
                this.loadPage(event.state.page);
            }
        });
    }

    async navigate(page) {
        // Update active navigation button
        document.querySelectorAll('.nav-btn').forEach(btn => btn.classList.remove('active'));

        const buttonMap = {
            '/': 'home-btn',
            '/about': 'about-btn',
            '/api-demo': 'api-demo-btn'
        };

        if (buttonMap[page]) {
            document.getElementById(buttonMap[page]).classList.add('active');
        }

        // Load the page
        await this.loadPage(page);

        // Update browser history
        history.pushState({ page }, '', page);
    }

    async loadPage(pagePath) {
        this.currentPage = pagePath;
        const mainContent = document.getElementById('main-content');

        // Show loading state
        mainContent.innerHTML = `
            <div class="loading">
                <div class="spinner"></div>
                <p>Loading page...</p>
            </div>
        `;

        try {
            // Request page content from Rust backend
            const htmlContent = await invoke('get_page_content', { page: pagePath });
            mainContent.innerHTML = htmlContent;

            // Initialize page-specific functionality
            if (pagePath === '/api-demo') {
                this.initializeApiDemo();
            }

        } catch (error) {
            console.error('Failed to load page:', error);
            mainContent.innerHTML = `
                <div class="content-card">
                    <h2>Error Loading Page</h2>
                    <div class="error">
                        <p>Failed to load page: ${pagePath}</p>
                        <p>Error: ${error}</p>
                    </div>
                </div>
            `;
        }
    }

    initializeApiDemo() {
        // Bind API demo functionality
        const testGetUsersBtn = document.getElementById('test-get-users');
        const testCreateUserBtn = document.getElementById('test-create-user');
        const testGetPostsBtn = document.getElementById('test-get-posts');
        const testCreatePostBtn = document.getElementById('test-create-post');

        if (testGetUsersBtn) {
            testGetUsersBtn.addEventListener('click', () => this.testGetUsers());
        }
        if (testCreateUserBtn) {
            testCreateUserBtn.addEventListener('click', () => this.testCreateUser());
        }
        if (testGetPostsBtn) {
            testGetPostsBtn.addEventListener('click', () => this.testGetPosts());
        }
        if (testCreatePostBtn) {
            testCreatePostBtn.addEventListener('click', () => this.testCreatePost());
        }

        // Bind form submissions
        const createUserForm = document.getElementById('create-user-form');
        const createPostForm = document.getElementById('create-post-form');

        if (createUserForm) {
            createUserForm.addEventListener('submit', (e) => this.handleCreateUser(e));
        }
        if (createPostForm) {
            createPostForm.addEventListener('submit', (e) => this.handleCreatePost(e));
        }
    }

    async testGetUsers() {
        const resultDiv = document.getElementById('users-result');
        if (!resultDiv) return;

        resultDiv.innerHTML = '<div style="color: var(--secondary-color);">Loading users...</div>';

        try {
            const response = await invoke('get_users');
            resultDiv.innerHTML = `
                <div style="color: var(--success-color); margin-bottom: 0.5rem;">✅ Users loaded successfully</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; overflow-x: auto; max-height: 200px; overflow-y: auto;">${JSON.stringify(response, null, 2)}</pre>
            `;
        } catch (error) {
            resultDiv.innerHTML = `
                <div style="color: var(--error-color); margin-bottom: 0.5rem;">❌ Failed to load users</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; color: var(--error-color);">${error}</pre>
            `;
        }
    }

    async testCreateUser() {
        const resultDiv = document.getElementById('users-result');
        if (!resultDiv) return;

        resultDiv.innerHTML = '<div style="color: var(--secondary-color);">Creating user...</div>';

        try {
            const response = await invoke('create_user', {
                name: 'Demo User',
                email: 'demo@example.com'
            });
            resultDiv.innerHTML = `
                <div style="color: var(--success-color); margin-bottom: 0.5rem;">✅ User created successfully</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; overflow-x: auto; max-height: 200px; overflow-y: auto;">${JSON.stringify(response, null, 2)}</pre>
            `;
        } catch (error) {
            resultDiv.innerHTML = `
                <div style="color: var(--error-color); margin-bottom: 0.5rem;">❌ Failed to create user</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; color: var(--error-color);">${error}</pre>
            `;
        }
    }

    async testGetPosts() {
        const resultDiv = document.getElementById('posts-result');
        if (!resultDiv) return;

        resultDiv.innerHTML = '<div style="color: var(--secondary-color);">Loading posts...</div>';

        try {
            const response = await invoke('get_posts');
            resultDiv.innerHTML = `
                <div style="color: var(--success-color); margin-bottom: 0.5rem;">✅ Posts loaded successfully</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; overflow-x: auto; max-height: 200px; overflow-y: auto;">${JSON.stringify(response, null, 2)}</pre>
            `;
        } catch (error) {
            resultDiv.innerHTML = `
                <div style="color: var(--error-color); margin-bottom: 0.5rem;">❌ Failed to load posts</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; color: var(--error-color);">${error}</pre>
            `;
        }
    }

    async testCreatePost() {
        const resultDiv = document.getElementById('posts-result');
        if (!resultDiv) return;

        resultDiv.innerHTML = '<div style="color: var(--secondary-color);">Creating post...</div>';

        try {
            const response = await invoke('create_post', {
                title: 'Hello from Tauri!',
                content: 'This is a demo post created from the desktop application.',
                author: 'Demo Author'
            });
            resultDiv.innerHTML = `
                <div style="color: var(--success-color); margin-bottom: 0.5rem;">✅ Post created successfully</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; overflow-x: auto; max-height: 200px; overflow-y: auto;">${JSON.stringify(response, null, 2)}</pre>
            `;
        } catch (error) {
            resultDiv.innerHTML = `
                <div style="color: var(--error-color); margin-bottom: 0.5rem;">❌ Failed to create post</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; color: var(--error-color);">${error}</pre>
            `;
        }
    }

    async handleCreateUser(event) {
        event.preventDefault();

        const formData = new FormData(event.target);
        const name = formData.get('name');
        const email = formData.get('email');

        const resultDiv = document.getElementById('users-result');
        if (!resultDiv) return;

        resultDiv.innerHTML = '<div style="color: var(--secondary-color);">Creating user...</div>';

        try {
            const response = await invoke('create_user', { name, email });
            resultDiv.innerHTML = `
                <div style="color: var(--success-color); margin-bottom: 0.5rem;">✅ User created successfully</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; overflow-x: auto; max-height: 200px; overflow-y: auto;">${JSON.stringify(response, null, 2)}</pre>
            `;

            // Clear form
            event.target.reset();
        } catch (error) {
            resultDiv.innerHTML = `
                <div style="color: var(--error-color); margin-bottom: 0.5rem;">❌ Failed to create user</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; color: var(--error-color);">${error}</pre>
            `;
        }
    }

    async handleCreatePost(event) {
        event.preventDefault();

        const formData = new FormData(event.target);
        const title = formData.get('title');
        const content = formData.get('content');
        const author = formData.get('author');

        const resultDiv = document.getElementById('posts-result');
        if (!resultDiv) return;

        resultDiv.innerHTML = '<div style="color: var(--secondary-color);">Creating post...</div>';

        try {
            const response = await invoke('create_post', { title, content, author });
            resultDiv.innerHTML = `
                <div style="color: var(--success-color); margin-bottom: 0.5rem;">✅ Post created successfully</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; overflow-x: auto; max-height: 200px; overflow-y: auto;">${JSON.stringify(response, null, 2)}</pre>
            `;

            // Clear form
            event.target.reset();
        } catch (error) {
            resultDiv.innerHTML = `
                <div style="color: var(--error-color); margin-bottom: 0.5rem;">❌ Failed to create post</div>
                <pre style="background: white; padding: 1rem; border-radius: 0.25rem; color: var(--error-color);">${error}</pre>
            `;
        }
    }
}

// Initialize the app when DOM is loaded
let app;
document.addEventListener('DOMContentLoaded', () => {
    app = new DenshaTauriExample();
});

// Handle Tauri-specific events
if (window.__TAURI__) {
    console.log('🚀 Densha Tauri Example initialized');

    // You can add additional Tauri-specific functionality here
    // such as file system operations, system dialogs, etc.
}
