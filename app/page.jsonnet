// Hello World Homepage - Kotoba JSONnet Template
// Following Kotoba's JSONnet-based DSL pattern
//
// File: app/page.jsonnet

// Define local variables and functions
local title = 'Welcome to Densha';
local description = 'Experience the power of Kotoba\'s JSONnet-based DSL for building modern web applications.';

// Create feature data
local features = [
  {
    icon: '⚡',
    color: 'blue',
    title: 'Fast',
    description: 'Built with Rust for maximum performance and reliability.',
  },
  {
    icon: '🔒',
    color: 'green',
    title: 'Type Safe',
    description: 'Leverage Rust\'s powerful type system for safer web applications.',
  },
  {
    icon: '🎨',
    color: 'purple',
    title: 'Modern UI',
    description: 'Beautiful, responsive UI components with Tailwind CSS.',
  },
];

// Helper function to create buttons
local createButton(text, variant, href) = {
  type: 'a',
  class: if variant == 'primary' then
    'bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors'
  else
    'bg-gray-600 text-white px-6 py-3 rounded-lg hover:bg-gray-700 transition-colors',
  href: href,
  text: text,
};

// Helper function to create feature cards
local createFeatureCard(feature) = {
  type: 'div',
  class: 'bg-white rounded-lg shadow-lg p-6',
  children: [
    {
      type: 'div',
      class: 'text-center',
      children: [
        {
          type: 'div',
          class: 'w-12 h-12 bg-' + feature.color + '-100 rounded-lg flex items-center justify-center mx-auto mb-4',
          children: [
            {
              type: 'span',
              class: 'text-2xl',
              text: feature.icon,
            },
          ],
        },
        {
          type: 'h3',
          class: 'text-xl font-semibold text-gray-900 mb-2',
          text: feature.title,
        },
        {
          type: 'p',
          class: 'text-gray-600',
          text: feature.description,
        },
      ],
    },
  ],
};

// Main template structure
{
  metadata: {
    title: title,
    description: description,
    layout: 'layout',
    styles: ['/globals.css'],
    scripts: [],
  },

  template: {
    type: 'div',
    class: 'max-w-4xl mx-auto py-8',
    children: [
      // Hero Section
      {
        type: 'section',
        class: 'text-center py-16',
        children: [
          {
            type: 'h1',
            class: 'text-5xl font-bold text-gray-900 mb-6',
            text: '🚀 ' + title,
          },
          {
            type: 'p',
            class: 'text-xl text-gray-600 mb-8 max-w-2xl mx-auto',
            text: description,
          },
          {
            type: 'div',
            class: 'space-x-4',
            children: [
              createButton('Get Started', 'primary', '/docs'),
              createButton('Learn More', 'secondary', '/about'),
            ],
          },
        ],
      },

      // Features Section
      {
        type: 'section',
        class: 'py-16',
        children: [
          {
            type: 'h2',
            class: 'text-3xl font-bold text-center text-gray-900 mb-12',
            text: 'Features',
          },
          {
            type: 'div',
            class: 'grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8',
            children: [
              // Generate feature cards using array comprehension
              createFeatureCard(feature) for feature in features
            ],
          },
        ],
      },
    ],
  },
}
