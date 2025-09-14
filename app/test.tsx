import React from 'react';

export default function TestPage() {
    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-4">
                Test TSX Page 🚀
            </h1>
            <p className="text-gray-600 mb-8">
                This is a TSX page that should be handled by the router.
            </p>
            <button className="btn btn-primary">
                Click me!
            </button>
        </div>
    );
}
